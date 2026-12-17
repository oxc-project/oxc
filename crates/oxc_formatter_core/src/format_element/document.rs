use std::ops::Deref;

use oxc_allocator::ArenaVec;

use crate::{PrintResult, Printed, Printer, PrinterOptions};

use super::{
    FormatElement, FormatElements,
    flat::Analyzer,
    tag::{LabelId, Tag, TagKind},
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
    /// the printer's group analysis (`format_element/flat.rs`) run on every group up front.
    /// Printing does not run it, the printer analyzes each group when it first reaches it.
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
    /// - Analyzing every group up front instead (every best fitting variant, each `Interned` once), with the same summaries,
    ///   cost about 7% more time on JS and on YAML with `proseWrap: always` than analyzing each group when the printer reaches it:
    ///   the difference is the content that is never printed (the variants not chosen, the content left out).
    /// - A measurement notes the mode of every group with an id it walks into, and a conditional content before its group
    ///   only printed because of such a note; a skip leaves the same notes as a walk (`FitsMeasurer::skip_flat_group`).
    /// - Compare instruction counts (as CodSpeed does), not wall time.
    pub(crate) fn propagate_expand(&self) {
        Analyzer::default().analyze_all(self.elements);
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
