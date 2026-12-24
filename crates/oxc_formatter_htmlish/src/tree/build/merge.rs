//! Siblings that print as one text: a simple inline element with the texts on both sides.

use oxc_allocator::StringBuilder;
use oxc_htmlish_parser::ast::NodeId;

use super::Builder;

impl Builder<'_> {
    /// `keep` extends over its siblings up to `last`, which leave the printed links.
    pub(super) fn absorb(&mut self, parent: NodeId, keep: NodeId, last: NodeId) {
        let last = self.tree[last];
        let facts = self.facts(keep);
        facts.span.end = last.span.end;
        facts.trailing_sensitive = last.trailing_sensitive;
        facts.has_trailing_spaces = last.has_trailing_spaces;
        facts.next = last.next;
        match last.next {
            Some(after_next) => self.facts(after_next).prev = Some(keep),
            None => self.facts(parent).last_child = Some(keep),
        }
    }

    /// `a<b>x</b>c` prints as one text:
    /// the text before absorbs the element and the text after.
    pub(super) fn merge_simple_elements(&mut self, parent: NodeId) {
        let mut next = self.tree[parent].first_child;
        while let Some(text) = next {
            // Prettier rebuilds the text from the parts (`<b >` prints `<b>`);
            // the source serves when it reads the same.
            // A chain's text is rebuilt once (`a<b >x</b>c<i>y</i>d`).
            // The end tag keeps its written name, htm's `<//>` included (DIVERGENCES.md#htm-closing-tag-as-written),
            // but where known names print lowercase (DIVERGENCES.md#tag-name-case).
            let mut rebuilt: Option<StringBuilder<'_>> = None;
            while let Some(id) = self.tree[text].next.filter(|&id| self.is_simple_element(id)) {
                let t = &self.tree;
                // `is_simple_element` checked each of these
                let (el, source) = (t.element(id).expect("an element"), t.source);
                let child = t[id].first_child.expect("one child");
                let after = t[id].next.expect("a text after");
                let end_tag = el.end_tag.expect("an end tag");
                // Not past a Svelte part taken out between them (`tree/build/svelte.rs`), whose source is no part of the text
                let contiguous =
                    t[text].span.end == t[id].span.start && t[id].span.end == t[after].span.start;
                // A suppressed text prints its source: it stops there, the next pass reading it whole as printed
                if t[text].suppressed && !contiguous {
                    break;
                }
                let (written, written_end) = (el.name.slice(source), end_tag.name.slice(source));
                let (name, end_name) =
                    (t.printed_name(id, el, written), t.printed_name(id, el, written_end));
                let plain = contiguous
                    && el.start_tag.slice(source).len() == written.len() + 2
                    && end_tag.span.slice(source).len() == written_end.len() + 3
                    && name == written
                    && end_name == written_end;
                if !plain || rebuilt.is_some() {
                    let value = rebuilt.get_or_insert_with(|| {
                        StringBuilder::from_str_in(t[text].span.slice(source), t.allocator)
                    });
                    for piece in [
                        "<",
                        name,
                        ">",
                        t[child].span.slice(source),
                        "</",
                        end_name,
                        ">",
                        t[after].span.slice(source),
                    ] {
                        value.push_str(piece);
                    }
                }
                self.absorb(parent, text, after);
            }
            if let Some(value) = rebuilt {
                self.tree.merged_texts.push((text, value.into_str()));
            }
            next = self.tree[text].next;
        }
    }

    /// An inline element with one word inside, glued to texts on both sides.
    fn is_simple_element(&self, id: NodeId) -> bool {
        let t = &self.tree;
        let (item, source) = (&t[id], t.source);
        let Some(el) = t.element(id) else { return false };
        let is_text = |id: NodeId| t.is_text(id);
        item.glued_before()
            && item.glued_after()
            && item.prev.is_some_and(is_text)
            && item.next.is_some_and(is_text)
            && el.attributes.is_empty()
            // Its conditional comments (`<!--[if IE]><!--><b><!--<![endif]-->`) are no part of a rebuilt text
            && item.condition.is_none()
            && el.end_tag.is_some_and(|tag| tag.ignored.is_none())
            && item.only_child().is_some_and(|child| {
                is_text(child)
                    && !t[child].has_leading_spaces
                    && !t[child].has_trailing_spaces
                    && !t[child].span.slice(source).bytes().any(|b| b.is_ascii_whitespace())
            })
    }
}
