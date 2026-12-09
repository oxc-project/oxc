use std::ops::Deref;

use oxc_allocator::ArenaVec;
use rustc_hash::FxHashMap;

use crate::{PrintResult, Printed, Printer, PrinterOptions};

use super::{
    FormatElement, FormatElements, Interned,
    tag::{self, LabelId, Tag, TagKind},
};

/// A formatted document.
#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub struct Document<'a> {
    elements: &'a [FormatElement<'a>],
    sorted_tailwind_classes: Vec<String>,
}

impl<'a> Document<'a> {
    /// Returns the format elements that make up this document.
    pub fn elements(&self) -> &'a [FormatElement<'a>] {
        self.elements
    }

    /// Returns the sorted Tailwind CSS classes referenced by `FormatElement::TailwindClass`.
    pub fn sorted_tailwind_classes(&self) -> &[String] {
        &self.sorted_tailwind_classes
    }
}

impl<'a> Document<'a> {
    /// Creates a new document from the given elements.
    pub fn new(
        elements: ArenaVec<'a, FormatElement<'a>>,
        sorted_tailwind_classes: Vec<String>,
    ) -> Self {
        Self { elements: elements.into_arena_slice(), sorted_tailwind_classes }
    }

    /// Consumes the document and returns its elements and sorted Tailwind CSS classes.
    pub fn into_elements_and_tailwind_classes(self) -> (&'a [FormatElement<'a>], Vec<String>) {
        (self.elements, self.sorted_tailwind_classes)
    }

    /// Prints the document: hands the elements to the `Printer`,
    /// which propagates group expansion itself, one group at a time as it reaches it (`format_element/flat.rs`).
    ///
    /// The single home of the print sequence:
    /// [`crate::Formatted::print`] and standalone raw-IR consumers
    /// (e.g. dispatched embedded IR wrapped into a temporary root) delegate here.
    ///
    /// # Errors
    /// Returns `PrintError` if the document contains invalid structure.
    pub fn print(self, source_size_hint: usize, options: PrinterOptions) -> PrintResult<Printed> {
        // A forward reference resolves only through the mode an earlier fits measurement happened to note
        // (the printer keeps that working, see `FitsMeasurer::skip_flat_group`): no formatter writes one, keep it so
        debug_assert!(
            !self.has_forward_group_ref(),
            "a conditional content or `indent_if_group_breaks` refers to a group that has not started yet"
        );
        let (elements, sorted_tailwind_classes) = self.into_elements_and_tailwind_classes();
        Printer::with_capacity(source_size_hint, options, &sorted_tailwind_classes).print(elements)
    }
}

impl Document<'_> {
    /// Sets a group's [`mode`](crate::tag::Group::mode) to [`crate::GroupMode::Propagated`] if the group contains any of:
    /// * a group whose [`mode`](crate::tag::Group::mode) is [`crate::GroupMode::Propagated`] or [`crate::GroupMode::Expand`].
    /// * a non-soft [line break](FormatElement::Line) whose [`LineMode::will_break()`](super::LineMode::will_break) is true.
    /// * a multiline [FormatElement::Text] whose `TextWidth` is not marked `without_expand_parent`.
    /// * a [FormatElement::ExpandParent]
    ///
    /// [`BestFitting`] elements act as expand boundaries,
    /// meaning that the fact that a [`BestFitting`]'s content expands is not propagated past the [`BestFitting`] element.
    ///
    /// [`BestFitting`]: FormatElement::BestFitting
    ///
    /// Only for consumers of the finalized IR ([`crate::Formatted::into_final_document`]):
    /// printing does not run this walk, the printer analyzes each group when it first reaches it (`format_element/flat.rs`).
    ///
    /// NOTE: How this walk left the print path
    /// Folding it into the IR builder, by tracking groups while elements are written, did not pay off:
    /// - #22851 tracked open groups in the buffer's `write_element` and precomputed `Interned::will_break`:
    ///   CodSpeed regressed by about 5% on `types.ts` and `RadixUIAdoptionSection.jsx`.
    /// - #27556 found recording per-group data while writing slower for every language than doing it in this walk.
    /// - Precomputing `will_break` alone at intern time costs about 4-5% instructions on the same files,
    ///   because most interned content is never queried.
    /// - Every builder writes through `Formatter::write_element`, so any per-element check there lands on the hottest path,
    ///   and some paths bypass it (`intern_exact`, `take_tail`, `Formatter::replace_end`, `clean_interned`, embedded and raw IR).
    ///
    /// What paid off instead works on the final IR, in the printer:
    /// - The analysis of a group stops at the first element that expands it, and the groups after that point
    ///   are analyzed when the printer gets to them, so an expanded group costs about what it did here.
    /// - A group that does not expand is noted with a flat summary (its width and edges),
    ///   which lets a fits measurement skip it in O(1): that is where the time comes back, not in the walk itself
    ///   (moving the walk alone, without the skip, cost about 3% instructions on JS).
    /// - A measurement notes the mode of every group with an id it walks into, and a conditional content before its group
    ///   only printed because of such a note; a skip leaves the same notes as a walk (`FitsMeasurer::skip_flat_group`),
    ///   and [`Document::print`] asserts that no such forward reference exists.
    /// - Compare instruction counts (as CodSpeed does), not wall time.
    pub(crate) fn propagate_expand(&self) {
        #[derive(Debug)]
        enum Enclosing<'a> {
            Group(&'a tag::Group),
            BestFitting,
        }

        fn expand_parent(enclosing: &[Enclosing]) {
            if let Some(Enclosing::Group(group)) = enclosing.last() {
                group.propagate_expand();
            }
        }

        fn propagate_expands<'a>(
            elements: &'a [FormatElement<'a>],
            enclosing: &mut Vec<Enclosing<'a>>,
            checked_interned: &mut FxHashMap<&'a Interned<'a>, bool>,
        ) -> bool {
            let mut expands = false;
            for element in elements {
                let element_expands = match element {
                    FormatElement::Tag(Tag::StartGroup(group)) => {
                        enclosing.push(Enclosing::Group(group));
                        false
                    }
                    FormatElement::Tag(Tag::EndGroup) => match enclosing.pop() {
                        Some(Enclosing::Group(group)) => !group.mode().is_flat(),
                        _ => false,
                    },
                    FormatElement::Interned(interned) => {
                        if let Some(interned_expands) = checked_interned.get(interned) {
                            *interned_expands
                        } else {
                            let interned_expands =
                                propagate_expands(interned, enclosing, checked_interned);
                            checked_interned.insert(interned, interned_expands);
                            interned_expands
                        }
                    }
                    FormatElement::BestFitting(best_fitting) => {
                        enclosing.push(Enclosing::BestFitting);

                        for variant in best_fitting.variants() {
                            propagate_expands(variant, enclosing, checked_interned);
                        }

                        enclosing.pop();
                        // BestFitting acts as a boundary, meaning there is no need to continue
                        // processing this element and we can move onto the next. However, we
                        // _don't_ set `expands = false`, because that ends up negating the
                        // expansion when processing `Interned` elements.
                        //
                        // Only interned lists are affected, because they cache the expansion value
                        // based on the value of `expands` at the end of iterating the children. If
                        // a `best_fitting` element occurs after the last expanding element, and we
                        // end up setting `expands = false` here, then the interned element ends up
                        // thinking that its content doesn't expand, even though it might. Example:
                        //   group(1,
                        //     interned 1 [
                        //       expand_parent,
                        //       best_fitting,
                        //     ]
                        //   )
                        //   group(2,
                        //     [ref interned 1]
                        //   )
                        // Here, `group(1)` gets expanded directly by the `expand_parent` element.
                        // This happens immediately, and then `expands = true` is set. The interned
                        // element continues processing, and encounters the `best_fitting`. If
                        // we set `expands = false` there, then the interned element's result ends
                        // up being `false`, even though it does actually expand. Then, when
                        // `group(2)` checks for expansion, it looks at the ref to `interned 1`,
                        // which thinks it doesn't expand, and so `group(2)` stays flat.
                        //
                        // By _not_ setting `expands = false`, even though `best_fitting` is a
                        // boundary for expansion, we ensure that any references to the interned
                        // element will get the correct value for whether the contained content
                        // actually expands, regardless of the order of elements within it.
                        //
                        // Instead, just returning false here enforces that `best_fitting` doesn't
                        // think it expands _itself_, but allows other sibling elements to still
                        // propagate their expansion.
                        false
                    }
                    // `FormatElement::Token` cannot contain line breaks
                    FormatElement::Text { text: _, width } => width.propagates_expand(),
                    FormatElement::ExpandParent => true,
                    FormatElement::Line(mode) => mode.propagates_expand(),
                    _ => false,
                };

                if element_expands {
                    expands = true;
                    expand_parent(enclosing);
                }
            }

            expands
        }

        let mut enclosing: Vec<Enclosing> = Vec::new();
        let mut interned = FxHashMap::default();
        propagate_expands(self, &mut enclosing, &mut interned);
    }
}

impl Document<'_> {
    /// Whether a conditional content or `indent_if_group_breaks` refers to a group that has not started yet
    /// in stream order, in some printed path: the printer would read that group's mode before it is known.
    /// A group counts as started after a `BestFitting` only if every variant starts it (one variant is printed).
    /// A line suffix is printed where it is flushed, later: references in it are not checked.
    ///
    /// For debug assertions and tests: it walks the whole document.
    pub(crate) fn has_forward_group_ref(&self) -> bool {
        #[derive(Default)]
        struct Check {
            started: Vec<bool>,
            /// Inside a line suffix
            suffix_depth: usize,
            /// The ids started, in order
            log: Vec<crate::GroupId>,
            found: bool,
        }

        impl Check {
            fn is_started(&self, id: crate::GroupId) -> bool {
                self.started.get(u32::from(id) as usize).copied().unwrap_or(false)
            }

            fn refer(&mut self, id: crate::GroupId) {
                self.found |= self.suffix_depth == 0 && !self.is_started(id);
            }

            fn start(&mut self, id: crate::GroupId) {
                let index = u32::from(id) as usize;
                if self.started.len() <= index {
                    self.started.resize(index + 1, false);
                }
                if !self.started[index] {
                    self.started[index] = true;
                    self.log.push(id);
                }
            }

            fn walk(&mut self, elements: &[FormatElement<'_>]) {
                for element in elements {
                    match element {
                        FormatElement::Tag(Tag::StartGroup(group)) => {
                            if let Some(id) = group.id() {
                                self.start(id);
                            }
                        }
                        FormatElement::Tag(Tag::StartConditionalContent(condition)) => {
                            if let Some(id) = condition.group_id {
                                self.refer(id);
                            }
                        }
                        FormatElement::Tag(Tag::StartIndentIfGroupBreaks(id)) => self.refer(*id),
                        FormatElement::Tag(Tag::StartLineSuffix) => self.suffix_depth += 1,
                        FormatElement::Tag(Tag::EndLineSuffix) => {
                            self.suffix_depth = self.suffix_depth.saturating_sub(1);
                        }
                        FormatElement::Interned(content) => self.walk(content),
                        FormatElement::BestFitting(best_fitting) => {
                            let base = self.log.len();
                            let variants = best_fitting.variants();
                            for variant in variants {
                                let from = self.log.len();
                                self.walk(variant);
                                // The next variant does not see the groups this one started
                                for &id in &self.log[from..] {
                                    self.started[u32::from(id) as usize] = false;
                                }
                            }
                            // Started after it: the groups every variant starts, logged once per variant.
                            // Counted in place, not in a map: `cargo allocs` runs with debug assertions
                            self.log[base..].sort_unstable_by_key(|&id| u32::from(id));
                            let (mut kept, mut i) = (base, base);
                            while let Some(&id) = self.log.get(i) {
                                let run =
                                    self.log[i..].iter().take_while(|&&other| other == id).count();
                                if run == variants.len() {
                                    self.log[kept] = id;
                                    kept += 1;
                                    self.started[u32::from(id) as usize] = true;
                                }
                                i += run;
                            }
                            self.log.truncate(kept);
                        }
                        // Listed, not `_`: a new element that holds content has to be walked here
                        FormatElement::Space
                        | FormatElement::Line(_)
                        | FormatElement::ExpandParent
                        | FormatElement::Token { .. }
                        | FormatElement::Text { .. }
                        | FormatElement::LineSuffixBoundary
                        | FormatElement::TailwindClass(_)
                        | FormatElement::EmbedPlaceholder(_)
                        | FormatElement::Tag(_) => {}
                    }
                }
            }
        }

        let mut check = Check::default();
        check.walk(self.elements);
        check.found
    }
}

impl<'a> Deref for Document<'a> {
    type Target = [FormatElement<'a>];

    fn deref(&self) -> &Self::Target {
        self.elements
    }
}

impl FormatElements for [FormatElement<'_>] {
    fn will_break(&self) -> bool {
        use Tag::{EndLineSuffix, StartLineSuffix};
        let mut ignore_depth = 0usize;

        for element in self {
            match element {
                // Line suffix: Ignore its content, except for direct `Line` elements (see below)
                FormatElement::Tag(StartLineSuffix) => {
                    ignore_depth += 1;
                }
                FormatElement::Tag(EndLineSuffix) => {
                    ignore_depth -= 1;
                }
                // No `ignore_depth` guard on purpose: like Prettier's `willBreak`,
                // any always-breaking line counts — even directly inside a line suffix,
                // and independently of whether it propagates expansion
                // (`HardWithoutExpand` answers "will this print a newline" with yes too).
                FormatElement::Line(line) if line.will_break() => {
                    return true;
                }
                element if ignore_depth == 0 && element.will_break() => {
                    return true;
                }
                _ => {}
            }
        }

        debug_assert_eq!(ignore_depth, 0, "Unclosed start container");

        false
    }

    fn may_directly_break(&self) -> bool {
        use Tag::{EndLineSuffix, StartLineSuffix};
        let mut ignore_depth = 0usize;

        for element in self {
            match element {
                // Line suffix
                // Ignore if any of its content breaks
                FormatElement::Tag(StartLineSuffix) => {
                    ignore_depth += 1;
                }
                FormatElement::Tag(EndLineSuffix) => {
                    ignore_depth -= 1;
                }
                FormatElement::Interned(interned)
                    if ignore_depth == 0 && interned.may_directly_break() =>
                {
                    return true;
                }

                element if ignore_depth == 0 && element.may_directly_break() => {
                    return true;
                }
                _ => {}
            }
        }

        debug_assert_eq!(ignore_depth, 0, "Unclosed start container");

        false
    }

    fn has_label(&self, expected: LabelId) -> bool {
        self.first().is_some_and(|element| element.has_label(expected))
    }

    fn start_tag(&self, kind: TagKind) -> Option<&Tag> {
        fn traverse_slice<'a>(
            slice: &'a [FormatElement],
            kind: TagKind,
            depth: &mut usize,
        ) -> Option<&'a Tag> {
            for element in slice.iter().rev() {
                match element {
                    FormatElement::Tag(tag) if tag.kind() == kind => {
                        if tag.is_start() {
                            if *depth == 0 {
                                // Invalid document
                                return None;
                            } else if *depth == 1 {
                                return Some(tag);
                            }
                            *depth -= 1;
                        } else {
                            *depth += 1;
                        }
                    }
                    FormatElement::Interned(interned) => {
                        match traverse_slice(interned, kind, depth) {
                            Some(start) => {
                                return Some(start);
                            }
                            // Reached end or invalid document
                            None if *depth == 0 => {
                                return None;
                            }
                            _ => {
                                // continue with other elements
                            }
                        }
                    }
                    _ => {}
                }
            }

            None
        }

        // Assert that the document ends at a tag with the specified kind;
        let _ = self.end_tag(kind);

        let mut depth = 0usize;

        traverse_slice(self, kind, &mut depth)
    }

    fn end_tag(&self, kind: TagKind) -> Option<&Tag> {
        self.last().and_then(|element| element.end_tag(kind))
    }
}

#[cfg(test)]
mod tests {
    use oxc_allocator::{Allocator, ArenaVec};

    use crate::{FormatElement, FormatElements, LineMode, format_element::Interned};

    #[test]
    fn will_break_deeply_nested_interned() {
        let allocator = &Allocator::new();

        for (line, expected) in [(LineMode::Soft, false), (LineMode::Hard, true)] {
            let mut elements = ArenaVec::from_array_in([FormatElement::Line(line)], &allocator);

            // The non-breaking path must traverse each interned slice only once.
            // Repeating it after a failed match guard makes this exponential in depth.
            for _ in 0..64 {
                elements = ArenaVec::from_array_in(
                    [FormatElement::Interned(Interned::new(elements))],
                    &allocator,
                );
            }

            assert_eq!(elements.will_break(), expected);
        }
    }
}
