//! Astro's compiler reads of the markup, for the shared builder:
//! the whitespace it leaves out at an edge (`@astrojs/compiler-rs`'s `is_edge_whitespace`), the `<script>` / `<style>` it takes out,
//! and an expression's markup chunks, each a flow of its own.

use oxc_formatter_core::spec::is_suppression_marker;
use oxc_htmlish_parser::{
    ast::{
        AstroExpression, AstroExpressionKind, AttributeKind, Element, ElementKind, Node, NodeId,
        NodeKind,
    },
    js,
};

use super::Builder;
use crate::{rules::LeftOut, tree::Tree};

impl Builder<'_> {
    /// Whether the compiler leaves child `id` of `parent` out where it is written, as it reads it at an edge (`is_edge_whitespace` in `@astrojs/compiler-rs`);
    /// `None` for what is neither rendered nor left out (the frontmatter, a doctype).
    /// Svelte's counterpart, which needs nothing left out, is `trims_edge`.
    pub(super) fn edge_role(&self, id: NodeId, parent: NodeId) -> Option<bool> {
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
    pub(super) fn is_left_out(&self, id: NodeId) -> bool {
        let t = &self.tree;
        let Some(el) = t.element(id).filter(|_| t.element_kind(id) == ElementKind::Html) else {
            return false;
        };
        match el.key {
            "style" => {
                !(["is:inline", "set:html", "set:text"]
                    .into_iter()
                    .any(|name| t.attribute_value(id, name).is_some())
                    || t.ancestors(id).any(|p| matches!(t.kind(p), NodeKind::AstroExpression(_)))
                    || t.in_non_hoistable(id))
            }
            "script" if t.rules.left_out == LeftOut::StylesScriptsComments => {
                t.is_hoisted_script(id)
            }
            _ => false,
        }
    }

    /// The markup chunks of Astro expression `id`, or of its attributes' expressions (`a={<b/>}`):
    /// each a flow of its own, as the document is, printed before the code holding it.
    pub(super) fn astro_chunks(&mut self, id: NodeId) {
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

    /// Astro's `<pre>⏎{x}`: the line break the parser drops after the start tag is whitespace before the `{}`,
    /// which its compiler puts in the HTML (`<pre>⏎${x}`), where the browser drops it and not one `x` starts with.
    pub(super) fn space_after_pre_lf(&mut self, parent: NodeId) {
        if let Some(first) = self.tree[parent].first_child
            && matches!(self.tree.kind(first), NodeKind::AstroExpression(_))
            && self.tree.element(parent).is_some_and(|el| el.leading_lf)
        {
            self.facts(first).has_leading_spaces = true;
        }
    }

    /// A `{}` of a JS comment only, `/* … */` or `// …`, that is a suppression marker (`{/* prettier-ignore */}`).
    pub(super) fn is_jsx_suppression(&self, expression: &AstroExpression) -> bool {
        expression.kind == AstroExpressionKind::Empty
            && js::lone_comment(expression.code.slice(self.tree.source))
                .is_some_and(is_suppression_marker)
    }
}

impl Tree<'_> {
    /// Astro's compiler hoists HTML `<script>` element `id` (`should_hoist_script`), in every `compressHTML` mode
    /// (`none` keeps its place, not its reading): of the attributes `hoists_script` names, in no `<svg>`, `<noscript>` or `<template>`.
    pub(in crate::tree) fn is_hoisted_script(&self, id: NodeId) -> bool {
        self.element(id)
            .filter(|el| self.element_kind(id) == ElementKind::Html && el.key == "script")
            .is_some_and(|el| hoists_script(self, el) && !self.in_non_hoistable(id))
    }

    /// `id` is in an `<svg>`, `<noscript>` or `<template>`, whose `<script>` / `<style>` Astro's compiler leaves where they are.
    fn in_non_hoistable(&self, id: NodeId) -> bool {
        self.ancestors(id).any(|p| {
            self.element(p).is_some_and(|el| matches!(el.key, "svg" | "noscript" | "template"))
        })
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
            "type" if t.static_value(attribute) == Some("module") => {
                module = true;
            }
            _ => other = true,
        }
    }
    if src { !module && !other } else { !any || (module && !other) }
}

/// Children counted as Astro's compiler reads them at an edge ([`Builder::edge_role`]).
#[derive(Clone, Copy, Default)]
pub(super) struct EdgeCounts {
    rendered: usize,
    pub(super) left_out: usize,
}

impl EdgeCounts {
    pub(super) fn add(&mut self, role: Option<bool>) {
        match role {
            Some(true) => self.left_out += 1,
            Some(false) => self.rendered += 1,
            None => {}
        }
    }

    pub(super) fn minus(self, other: Self) -> Self {
        Self { rendered: self.rendered - other.rendered, left_out: self.left_out - other.left_out }
    }

    /// Nothing rendered, one left out at least: whitespace past them renders nothing.
    pub(super) fn at_edge(self) -> bool {
        self.rendered == 0 && self.left_out > 0
    }
}

/// `{" "}`: an Astro expression of a string whose value is one space (`js::is_space_string`), which JSX reads, and JS prints, as whitespace (Astro's `jsx`).
/// It must agree with JS's test (`oxc_formatter`'s `utils::jsx::is_whitespace_jsx_expression`), or a space JS prints is read otherwise on the next pass.
pub(super) fn is_jsx_space(node: &Node<'_>, source: &str) -> bool {
    matches!(&node.kind, NodeKind::AstroExpression(expression) if js::is_space_string(expression.code.slice(source)))
}
