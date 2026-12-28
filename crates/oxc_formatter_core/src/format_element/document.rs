use std::ops::Deref;

use oxc_allocator::ArenaVec;

use crate::{PrintResult, Printed, Printer, PrinterOptions};

use super::{
    FormatElement, FormatElements,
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
    pub(crate) fn into_elements_and_tailwind_classes(
        self,
    ) -> (&'a [FormatElement<'a>], Vec<String>) {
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

impl<'a> Deref for Document<'a> {
    type Target = [FormatElement<'a>];

    fn deref(&self) -> &Self::Target {
        self.elements
    }
}

impl FormatElements for [FormatElement<'_>] {
    fn will_break(&self) -> bool {
        let mut ignore_depth = 0usize;

        // One `match` per element: this walks the content of most calls, at every nesting level
        for element in self {
            let breaks = match element {
                FormatElement::ExpandParent => true,
                // No `ignore_depth` check on purpose: like Prettier's `willBreak`,
                // any always-breaking line counts — even directly inside a line suffix,
                // and independently of whether it propagates expansion
                // (`HardWithoutExpand` answers "will this print a newline" with yes too).
                FormatElement::Line(line) if line.will_break() => return true,
                // NOTE: intentionally `propagates_expand`, not a will-break analogue:
                // a `without_expand_parent` text's embedded newlines don't count as breaking here,
                // while a `HardWithoutExpand` LINE does (the line above)
                FormatElement::Text { text: _, width } => width.propagates_expand(),
                FormatElement::Tag(Tag::StartGroup(group)) => !group.mode().is_flat(),
                // Line suffix: Ignore its content, except for direct `Line` elements (see above)
                // and one that may print in place
                FormatElement::Tag(Tag::StartLineSuffix(mode)) => {
                    ignore_depth += usize::from(ignore_depth > 0 || !mode.in_place);
                    false
                }
                FormatElement::Tag(Tag::EndLineSuffix) => {
                    ignore_depth = ignore_depth.saturating_sub(1);
                    false
                }
                FormatElement::Interned(interned) => ignore_depth == 0 && interned.will_break(),
                // Traverse into the most flat version because the content is guaranteed to expand when even
                // the most flat version contains some content that forces a break.
                FormatElement::BestFitting(best_fitting) => {
                    ignore_depth == 0 && best_fitting.most_flat().will_break()
                }
                // `FormatElement::Token` cannot contain line breaks
                FormatElement::Token { .. }
                | FormatElement::Line(_)
                | FormatElement::LineSuffixBoundary { .. }
                | FormatElement::Space
                | FormatElement::Tag(_)
                | FormatElement::TailwindClass(_)
                | FormatElement::EmbedPlaceholder(_) => false,
            };
            if breaks && ignore_depth == 0 {
                return true;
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
                // Ignore if any of its content breaks, except for one that may print in place
                FormatElement::Tag(StartLineSuffix(mode)) => {
                    ignore_depth += usize::from(ignore_depth > 0 || !mode.in_place);
                }
                FormatElement::Tag(EndLineSuffix) => {
                    ignore_depth = ignore_depth.saturating_sub(1);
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
