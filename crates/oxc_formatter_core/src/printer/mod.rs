mod call_stack;
pub mod error;
mod line_suffixes;
mod options;
mod queue;
mod stack;

use std::num::NonZeroU8;

pub use options::*;
use oxc_data_structures::code_buffer::{self, CodeBuffer};
use unicode_width::UnicodeWidthChar;

use crate::{
    ActualStart, BestFittingElement, Condition, DedentMode, FormatElement, GroupId, IndentStyle,
    IndentWidth, InvalidDocumentError, LineMode, LineSuffixMode, PrintError, PrintMode, Tag,
    TagKind,
    format_element::{
        TextWidth,
        flat::{Analyzer, Flat, FlatTag, ends_group_at},
        tag::{Group, Prefix},
        text_width,
    },
};

use self::call_stack::{
    CallStack, FitsCallStack, IndentStack, PrintCallStack, PrintElementArgs, PrintIndentStack,
    StackFrame, SuffixStack,
};
use self::line_suffixes::{LineSuffixEntry, LineSuffixes};
use self::queue::{
    AllPredicate, FitsEndPredicate, FitsQueue, PrintQueue, Queue, SingleEntryPredicate,
};

pub type PrintResult<T> = Result<T, PrintError>;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Printed {
    code: String,
}

impl Printed {
    pub fn new(code: String) -> Self {
        Self { code }
    }

    /// Access the resulting code, borrowing the result
    pub fn as_code(&self) -> &str {
        &self.code
    }

    /// Access the resulting code, consuming the result
    pub fn into_code(self) -> String {
        self.code
    }
}

/// Prints the format elements into a string
#[derive(Debug, Default)]
pub struct Printer<'a> {
    options: PrinterOptions,
    state: PrinterState<'a>,
}

impl<'a> Printer<'a> {
    pub fn new(options: PrinterOptions, sorted_tailwind_classes: &'a [String]) -> Self {
        Self::with_capacity(0, options, sorted_tailwind_classes)
    }

    /// Construct a [`Printer`] with the underlying output buffer pre-sized to
    /// at least `capacity` bytes.
    ///
    /// Use the source-text length as the hint when known — formatted output is
    /// typically within a small factor of the input size, so this eliminates
    /// the doubling-growth reallocations of a multi-megabyte buffer (each of
    /// which copies the full buffer's bytes).
    pub fn with_capacity(
        capacity: usize,
        options: PrinterOptions,
        sorted_tailwind_classes: &'a [String],
    ) -> Self {
        let (indent_char, indent_width) = match options.indent_style() {
            IndentStyle::Tab => (code_buffer::IndentChar::Tab, 1),
            IndentStyle::Space => {
                (code_buffer::IndentChar::Space, options.indent_width().value() as usize)
            }
        };
        let buffer = CodeBuffer::with_capacity_and_indent(capacity, indent_char, indent_width);
        Self { options, state: PrinterState::new(buffer, sorted_tailwind_classes) }
    }

    /// Prints the passed in element as well as all its content
    ///
    /// # Errors
    ///
    /// Returns a [`PrintError`] if the document contains invalid or unbalanced elements.
    pub fn print(mut self, document: &'a [FormatElement<'a>]) -> PrintResult<Printed> {
        let mut stack = PrintCallStack::new(PrintElementArgs::new());
        let mut queue: PrintQueue<'a> = PrintQueue::new(document);
        let mut indent_stack = PrintIndentStack::new(Indention::default());

        while let Some(element) = queue.pop() {
            self.print_element(&mut stack, &mut indent_stack, &mut queue, element)?;

            if queue.is_empty() {
                self.flush_line_suffixes(&mut queue, &mut stack, &mut indent_stack, None);
            }
        }

        Ok(Printed::new(self.state.buffer.into_string()))
    }

    /// Prints a single element and push the following elements to queue
    fn print_element(
        &mut self,
        stack: &mut PrintCallStack,
        indent_stack: &mut PrintIndentStack,
        queue: &mut PrintQueue<'a>,
        element: &'a FormatElement,
    ) -> PrintResult<()> {
        use Tag::{
            EndAlign, EndConditionalContent, EndDedent, EndEntry, EndFill, EndGroup, EndHostFrame,
            EndHostPart, EndIndent, EndIndentIfGroupBreaks, EndLabelled, EndLineSuffix,
            EndMarkAsRoot, EndPrefix, StartAlign, StartConditionalContent, StartDedent, StartEntry,
            StartFill, StartGroup, StartHostFrame, StartHostPart, StartIndent,
            StartIndentIfGroupBreaks, StartLabelled, StartLineSuffix, StartMarkAsRoot, StartPrefix,
        };

        let args = stack.top();
        match element {
            FormatElement::Space => {
                if self.state.line_width > 0 {
                    self.state.pending_space = true;
                }
            }

            FormatElement::Token { .. } | FormatElement::Text { .. } => {
                self.print_leaf(element, args.mode());
            }
            FormatElement::Line(line_mode) => {
                if self.print_leaf(element, args.mode()) {
                    return Ok(());
                }
                // Not a flat soft line: it breaks a flat group
                if args.mode().is_flat() {
                    self.state.measured_group_fits = false;
                }

                if self.state.line_suffixes.has_pending() {
                    self.flush_line_suffixes(queue, stack, indent_stack, Some(element));
                    return Ok(());
                }

                if let LineMode::ExactLineBreaks(count) = line_mode {
                    // Exactly `count` breaks, exempt from the collapsing and capping below (see `exact_line_breaks`).
                    // From mid-line the first break ends the current line;
                    // the rest (all of them from the start of a line) are blank lines, which carry no indention of their own.
                    let count = count.get();
                    // A blank line is left behind from the start of a line always,
                    // mid-line only when a break remains after the line-ending one.
                    let leaves_blank = count > 1 || self.state.line_width == 0;
                    let indention = indent_stack.indention();
                    for _ in 0..count {
                        self.print_line_break(indention);
                    }
                    self.state.has_empty_line = leaves_blank;
                    self.state.pending_space = false;
                    return Ok(());
                }

                if line_mode == &LineMode::Literal {
                    self.print_literal_line(indent_stack.root());
                    return Ok(());
                }

                // Only print a newline if the current line isn't already empty.
                //
                // NOTE: no end-of-line trimming happens here (unlike Prettier's `printDocToString`):
                // the pending space/indent mechanisms never materialize at a line end,
                // and Text/Token content is the emitter's responsibility to keep trimmed.
                let indention = indent_stack.indention();
                if self.state.line_width > 0 {
                    self.print_line_break(indention);
                    self.state.has_empty_line = false;
                }

                // Print a second line break if this is an empty line
                if line_mode.is_empty_line() && !self.state.has_empty_line {
                    self.print_line_break(indention);
                    self.state.has_empty_line = true;
                }

                self.state.pending_space = false;
                self.state.pending_indent = indention;
            }

            FormatElement::ExpandParent => {
                // Handled by the group analysis (`format_element/flat.rs`)
            }

            FormatElement::LineSuffixBoundary { .. } => {
                const HARD_BREAK: &FormatElement = &FormatElement::Line(LineMode::Hard);
                self.flush_line_suffixes(queue, stack, indent_stack, Some(HARD_BREAK));
            }

            FormatElement::BestFitting(best_fitting) => {
                self.print_best_fitting(best_fitting, queue, stack, indent_stack)?;
            }

            FormatElement::Interned(content) => {
                queue.extend_back(content);
            }

            FormatElement::Tag(StartGroup(group)) => {
                if !group.is_computed() {
                    self.state.analyzer.analyze_group(group, queue.current(), queue.rest());
                }
                let flat = flat_in_place(group, queue.current());
                let group_mode = if group.mode().is_flat() {
                    match args.mode() {
                        PrintMode::Flat if self.state.measured_group_fits => {
                            // A parent group has already verified that this group fits on a single line
                            // Thus, just continue in flat mode
                            PrintMode::Flat
                        }
                        // The printer is either in expanded mode or it's necessary to re-measure if the group fits
                        // because the printer printed a line break
                        _ => {
                            self.state.measured_group_fits = true;

                            if let Some(id) = group.id() {
                                self.state.group_modes.insert_print_mode(id, PrintMode::Flat);
                            }

                            // Measure to see if the group fits up on a single line. If that's the case,
                            // print the group in "flat" mode, otherwise continue in expanded mode
                            let fits = if flat.is_some() {
                                self.fits_with(queue, stack, flat)?
                            } else {
                                stack.push(TagKind::Group, args.with_print_mode(PrintMode::Flat));
                                let fits = self.fits(queue, stack)?;
                                stack.pop(TagKind::Group)?;
                                fits
                            };

                            if fits { PrintMode::Flat } else { PrintMode::Expanded }
                        }
                    }
                } else {
                    PrintMode::Expanded
                };

                if let Some(id) = group.id() {
                    self.state.group_modes.insert_print_mode(id, group_mode);
                }

                // Nothing in a group with a summary is left to decide once it prints flat
                if group_mode.is_flat()
                    && let Some((_, len)) = flat
                {
                    #[cfg(debug_assertions)]
                    let depth = stack.stack().len();
                    self.print_flat(&queue.current()[..len], stack);
                    #[cfg(debug_assertions)]
                    assert_eq!(
                        stack.stack().len(),
                        depth,
                        "a start tag without its end tag in a group with a flat summary"
                    );
                    queue.skip(len + 1);
                } else {
                    stack.push(TagKind::Group, args.with_print_mode(group_mode));
                }
            }

            FormatElement::Tag(StartFill) => {
                self.print_fill_entries(queue, stack, indent_stack)?;
            }

            FormatElement::Tag(StartIndent) => {
                indent_stack.indent(self.options.indent_style());
                stack.push(TagKind::Indent, args);
            }

            FormatElement::Tag(StartDedent(mode)) => {
                match mode {
                    DedentMode::Level => indent_stack.start_dedent(),
                    DedentMode::Root => indent_stack.reset_indent(),
                }
                stack.push(TagKind::Dedent, args);
            }

            FormatElement::Tag(StartAlign(align)) => {
                indent_stack.align(align.count());
                stack.push(TagKind::Align, args);
            }

            FormatElement::Tag(StartPrefix(prefix)) => {
                indent_stack.prefix(
                    *prefix,
                    &mut self.state.prefix_nodes,
                    self.options.indent_style(),
                );
                stack.push(TagKind::Prefix, args);
            }

            FormatElement::Tag(StartMarkAsRoot(embedded)) => {
                // An `embedded_root` records its own indention, a plain root inherits the enclosing one
                let text_root =
                    if *embedded { Some(indent_stack.indention()) } else { self.state.text_root() };
                self.state.text_roots.push(text_root);
                indent_stack.mark_root();
                stack.push(TagKind::MarkAsRoot, args);
            }

            FormatElement::Tag(tag @ EndMarkAsRoot) => {
                stack.pop(tag.kind())?;
                self.state.text_roots.pop();
                indent_stack.end_mark_root();
            }

            FormatElement::Tag(StartHostFrame(depth)) => {
                self.state.host_frames.push(HostFrame {
                    depth: *depth,
                    root: indent_stack.root(),
                    text_root: self.state.text_root(),
                    prefix: indent_stack.indention().prefix,
                });
                stack.push(TagKind::HostFrame, args);
            }

            FormatElement::Tag(tag @ EndHostFrame) => {
                stack.pop(tag.kind())?;
                self.state.host_frames.pop();
            }

            FormatElement::Tag(StartHostPart(depth)) => {
                let indention = indent_stack.indention();
                // Without the host's frame, the part resolves where it is
                let (root, text_root, indention) =
                    match self.state.host_frames.iter().rev().find(|frame| frame.depth == *depth) {
                        Some(&frame) => (
                            frame.root,
                            frame.text_root,
                            self.spaced_prefixes(indention, frame.prefix),
                        ),
                        None => (indent_stack.root(), self.state.text_root(), indention),
                    };
                self.state.text_roots.push(text_root);
                self.state.host_part_starts.push(self.state.buffer.len());
                indent_stack.start_host_part(root, indention);
                stack.push(TagKind::HostPart, args);
            }

            FormatElement::Tag(tag @ EndHostPart) => {
                stack.pop(tag.kind())?;
                self.state.text_roots.pop();
                indent_stack.end_host_part();
                // A line the part broke and left empty continues in the child (a part that printed nothing broke none)
                let start = self.state.host_part_starts.pop();
                if self.state.line_width == 0 && start != Some(self.state.buffer.len()) {
                    self.state.pending_indent = indent_stack.indention();
                }
            }

            FormatElement::Tag(StartConditionalContent(Condition { mode, group_id })) => {
                let group_mode = match group_id {
                    None => args.mode(),
                    Some(id) => self.state.group_modes.unwrap_print_mode(*id, element),
                };

                if group_mode == *mode {
                    stack.push(TagKind::ConditionalContent, args);
                } else {
                    queue.skip_content(TagKind::ConditionalContent);
                }
            }

            FormatElement::Tag(StartIndentIfGroupBreaks(group_id)) => {
                let indented = self.state.group_modes.unwrap_print_mode(*group_id, element)
                    == PrintMode::Expanded;

                if indented {
                    indent_stack.indent(self.options.indent_style);
                }

                stack.push(TagKind::IndentIfGroupBreaks, args.with_indented(indented));
            }

            FormatElement::Tag(StartLineSuffix(LineSuffixMode { in_place: true, .. }))
                if !self.state.line_suffixes.has_pending() =>
            {
                stack.push(TagKind::LineSuffix, args);
                let indention = indent_stack.indention();
                indent_stack.current_stack_mut().push(indention);
            }
            FormatElement::Tag(StartLineSuffix(mode)) => {
                indent_stack.push_suffix(indent_stack.indention());
                self.state.line_suffixes.extend(
                    args,
                    mode.apart,
                    queue.iter_content(TagKind::LineSuffix),
                );
            }
            FormatElement::Tag(tag @ (StartLabelled(_) | StartEntry)) => {
                stack.push(tag.kind(), args);
            }
            FormatElement::Tag(
                tag @ (EndLabelled | EndEntry | EndGroup | EndConditionalContent | EndFill),
            ) => {
                stack.pop(tag.kind())?;
            }
            FormatElement::Tag(tag @ EndIndentIfGroupBreaks(_)) => {
                // Undoes what the start tag did: the group's mode now may differ
                if stack.pop(tag.kind())?.indented() {
                    indent_stack.pop();
                }
            }
            FormatElement::Tag(tag @ (EndIndent | EndAlign | EndPrefix | EndLineSuffix)) => {
                stack.pop(tag.kind())?;
                indent_stack.pop();
            }
            FormatElement::Tag(tag @ EndDedent(mode)) => {
                match mode {
                    DedentMode::Level => indent_stack.end_dedent(),
                    DedentMode::Root => indent_stack.pop(),
                }
                stack.pop(tag.kind())?;
            }
            FormatElement::TailwindClass { index, wrap } => {
                let text = self.state.sorted_tailwind_classes.get(*index);
                // A dangling index silently DELETES the class list from the output,
                // so fail loudly in debug builds instead.
                debug_assert!(
                    text.is_some(),
                    "TailwindClass index {index} out of bounds ({} classes): \
                     Did a root formatter finalize its `Document` from another class scope?",
                    self.state.sorted_tailwind_classes.len(),
                );
                if let Some(text) = text {
                    if *wrap {
                        self.print_wrapped_class_list(
                            text,
                            args.mode(),
                            indent_stack.indention(),
                            queue,
                            stack,
                        )?;
                    } else {
                        let width = TextWidth::from_text(text, self.options.indent_width);
                        self.print_text(Text::Text { text, width });
                    }
                }
            }
            FormatElement::EmbedPlaceholder(index) => {
                // The embedding host must replace this marker before printing.
                // If one survives, it would silently vanish from the output,
                // so fail loudly in debug builds.
                debug_assert!(
                    false,
                    "EmbedPlaceholder({index}) reached the printer — the host must \
                     replace it with the embedded interpolation before printing",
                );
            }
        }

        Ok(())
    }

    fn fits(&mut self, queue: &PrintQueue<'a>, stack: &PrintCallStack) -> PrintResult<bool> {
        self.fits_with(queue, stack, None)
    }

    /// `flat_group`: the flat summary of a group whose content the queue starts with, to skip it.
    fn fits_with(
        &mut self,
        queue: &PrintQueue<'a>,
        stack: &PrintCallStack,
        flat_group: Option<(Flat, usize)>,
    ) -> PrintResult<bool> {
        let mut measure = FitsMeasurer::new(queue, stack, self);
        let skipped = flat_group.and_then(|(flat, len)| measure.skip_flat_group(flat, len));
        let result = match skipped {
            Some(Fits::No) => Ok(false),
            Some(_) => measure.fits(&mut AllPredicate),
            None => {
                if flat_group.is_some() {
                    // Not skipped: measured element by element, in the group
                    let args = measure.stack.top();
                    measure.stack.push(TagKind::Group, args.with_print_mode(PrintMode::Flat));
                }
                measure.fits(&mut AllPredicate)
            }
        };
        measure.finish();
        result
    }

    /// Prints the content of a group that has a flat summary, flat:
    /// nothing in it depends on the state of the printer and it has no line break,
    /// so what is printed is its texts and spaces.
    ///
    /// `stack`: in debug builds, its tags are paired on the call stack as on the normal path,
    /// which returns an error for unbalanced tags where this would print them
    #[cfg_attr(
        not(debug_assertions),
        expect(
            clippy::only_used_in_recursion,
            reason = "the call stack is checked in debug builds only"
        )
    )]
    fn print_flat(&mut self, elements: &'a [FormatElement<'a>], stack: &mut PrintCallStack) {
        let mut i = 0;
        while let Some(element) = elements.get(i) {
            i += 1;
            #[cfg(debug_assertions)]
            if let FormatElement::Tag(tag) = element {
                // Content left out when flat is skipped below with its end tag
                let left_out = matches!(tag, Tag::StartConditionalContent(condition) if condition.mode == PrintMode::Expanded);
                if tag.is_start() {
                    if !left_out {
                        stack.push(tag.kind(), stack.top());
                    }
                } else if let Err(error) = stack.pop(tag.kind()) {
                    panic!("{error:?} in a group with a flat summary");
                }
            }
            match element {
                FormatElement::Token { .. }
                | FormatElement::Text { .. }
                | FormatElement::Line(LineMode::SoftOrSpace | LineMode::Soft) => {
                    self.print_leaf(element, PrintMode::Flat);
                }
                FormatElement::Space => {
                    if self.state.line_width > 0 {
                        self.state.pending_space = true;
                    }
                }
                FormatElement::Interned(content) => self.print_flat(content, stack),
                FormatElement::BestFitting(best_fitting) => {
                    self.print_flat(best_fitting.most_flat(), stack);
                }
                FormatElement::Tag(tag) => match tag.flat() {
                    FlatTag::StartConditional(PrintMode::Expanded) => {
                        i = end_of_left_out(elements, i);
                    }
                    FlatTag::StartGroup(group) => {
                        if let Some(id) = group.id() {
                            self.state.group_modes.insert_print_mode(id, PrintMode::Flat);
                        }
                    }
                    // It indents only the lines inside it, and a flat group has none.
                    // Its group's mode is read as on the normal path, which panics on an unknown group
                    FlatTag::IndentIfGroupBreaks(id) => {
                        self.state.group_modes.unwrap_print_mode(id, element);
                    }
                    FlatTag::StartConditional(PrintMode::Flat)
                    | FlatTag::EndConditional
                    | FlatTag::EndGroup
                    | FlatTag::Neutral => {}
                    // A group that holds one has no summary (`Analyzer::walk`)
                    FlatTag::StartOpaque | FlatTag::EndLineSuffix | FlatTag::Unsupported => {
                        debug_assert!(false, "{element:?} in a group with a flat summary");
                    }
                },
                // A group that holds one of these has no summary (`Analyzer::walk`)
                FormatElement::Line(
                    LineMode::Hard
                    | LineMode::HardWithoutExpand
                    | LineMode::Empty
                    | LineMode::EmptyWithoutExpand
                    | LineMode::ExactLineBreaks(_)
                    | LineMode::Literal,
                )
                | FormatElement::ExpandParent
                | FormatElement::LineSuffixBoundary { .. }
                | FormatElement::TailwindClass { .. }
                | FormatElement::EmbedPlaceholder(_) => {
                    debug_assert!(false, "{element:?} in a group with a flat summary");
                }
            }
        }
    }

    fn flush_line_suffixes(
        &mut self,
        queue: &mut PrintQueue<'a>,
        stack: &mut PrintCallStack,
        indent_stack: &mut PrintIndentStack,
        line_break: Option<&'a FormatElement>,
    ) {
        let suffixes = self.state.line_suffixes.take_pending();

        if suffixes.len() > 0 {
            // Print this line break element again once all the line suffixes have been flushed
            if let Some(line_break) = line_break {
                queue.push(line_break);
            }
            indent_stack.flush_suffixes();
            for entry in suffixes.rev() {
                match entry {
                    LineSuffixEntry::Suffix(suffix) => {
                        queue.push(suffix);
                    }
                    LineSuffixEntry::Args(args) => {
                        const LINE_SUFFIX_END: &FormatElement =
                            &FormatElement::Tag(Tag::EndLineSuffix);
                        stack.push(TagKind::LineSuffix, args);
                        queue.push(LINE_SUFFIX_END);
                    }
                }
            }
        }
    }

    fn print_best_fitting(
        &mut self,
        best_fitting: &'a BestFittingElement,
        queue: &mut PrintQueue<'a>,
        stack: &mut PrintCallStack,
        indent_stack: &mut PrintIndentStack,
    ) -> PrintResult<()> {
        let args = stack.top();

        if args.mode().is_flat() && self.state.measured_group_fits {
            queue.extend_back(best_fitting.most_flat());
            self.print_entry(queue, stack, indent_stack, args)
        } else {
            self.state.measured_group_fits = true;

            let (most_expanded, remaining_variants) =
                best_fitting.split_to_most_expanded_and_flat_variants();

            for variant in remaining_variants {
                // Test if this variant fits and if so, use it. Otherwise try the next
                // variant.

                // Try to fit only the first variant on a single line
                if !matches!(variant.first(), Some(&FormatElement::Tag(Tag::StartEntry))) {
                    return invalid_start_tag(TagKind::Entry, variant.first());
                }

                let entry_args = args.with_print_mode(PrintMode::Flat);

                // Skip the first element because we want to override the args for the entry and the
                // args must be popped from the stack as soon as it sees the matching end entry.
                let content = &variant[1..];

                queue.extend_back(content);
                stack.push(TagKind::Entry, entry_args);
                let variant_fits = self.fits(queue, stack)?;
                stack.pop(TagKind::Entry)?;

                // Remove the content slice because printing needs the variant WITH the start entry
                let popped_slice = queue.pop_slice();
                debug_assert_eq!(popped_slice, Some(content));

                if variant_fits {
                    queue.extend_back(variant);
                    return self.print_entry(queue, stack, indent_stack, entry_args);
                }
            }

            // No variant fits, take the last (most expanded) as fallback
            queue.extend_back(most_expanded);
            self.print_entry(queue, stack, indent_stack, args.with_print_mode(PrintMode::Expanded))
        }
    }

    /// Tries to fit as much content as possible on a single line.
    ///
    /// `Fill` is a sequence of *item*, *separator*, *item*, *separator*, *item*, ... entries.
    /// The goal is to fit as many items (with their separators) on a single line as possible and
    /// first expand the *separator* if the content exceeds the print width and only fallback to expanding
    /// the *item*s if the *item* or the *item* and the expanded *separator* don't fit on the line.
    ///
    /// The implementation handles the following 5 cases:
    ///
    /// * The *item*, *separator*, and the *next item* fit on the same line.
    ///   Print the *item* and *separator* in flat mode.
    /// * The *item* and *separator* fit on the line but there's not enough space for the *next item*.
    ///   Print the *item* in flat mode and the *separator* in expanded mode.
    /// * The *item* fits on the line but the *separator* does not in flat mode.
    ///   Print the *item* in flat mode and the *separator* in expanded mode.
    /// * The *item* fits on the line but the *separator* does not in flat **NOR** expanded mode.
    ///   Print the *item* and *separator* in expanded mode.
    /// * The *item* does not fit on the line.
    ///   Print the *item* and *separator* in expanded mode.
    fn print_fill_entries(
        &mut self,
        queue: &mut PrintQueue<'a>,
        stack: &mut PrintCallStack,
        indent_stack: &mut PrintIndentStack,
    ) -> PrintResult<()> {
        let args = stack.top();

        // It's already known that the content fit, print all items in flat mode.
        if self.state.measured_group_fits && args.mode().is_flat() {
            stack.push(TagKind::Fill, args.with_print_mode(PrintMode::Flat));
            return Ok(());
        }

        stack.push(TagKind::Fill, args);

        // This fill may itself be printed inside another fill's item;
        // its own decisions take over for the duration of this call
        // (a nested fill's entries pair with the nested fill's separators, not the outer one's).
        let saved_fill_separator_mode = self.state.fill_separator_mode.take();

        while matches!(queue.top(), Some(FormatElement::Tag(Tag::StartEntry))) {
            let mut measurer = FitsMeasurer::new_flat(queue, stack, self);

            // The number of item/separator pairs that fit on the same line.
            let mut flat_pairs = 0usize;
            let mut item_fits = measurer.fill_item_fits()?;

            let last_pair_layout = if item_fits {
                // Measure the remaining pairs until the first item or separator that does not fit (or the end of the fill element).
                // Optimisation to avoid re-measuring the next-item twice:
                // * Once when measuring if the *item*, *separator*, *next-item* fit
                // * A second time when measuring if *next-item*, *separator*, *next-next-item* fit.
                loop {
                    // Item that fits without a following separator.
                    if !matches!(measurer.queue.top(), Some(FormatElement::Tag(Tag::StartEntry))) {
                        break FillPairLayout::Flat;
                    }

                    let separator_fits = measurer.fill_separator_fits(PrintMode::Flat)?;

                    // Item fits but the flat separator does not.
                    if !separator_fits {
                        break FillPairLayout::ItemMaybeFlat;
                    }

                    // Last item/separator pair that both fit
                    if !matches!(measurer.queue.top(), Some(FormatElement::Tag(Tag::StartEntry))) {
                        break FillPairLayout::Flat;
                    }

                    item_fits = measurer.fill_item_fits()?;

                    if item_fits {
                        flat_pairs += 1;
                    } else {
                        // Item and separator both fit, but the next element doesn't.
                        // Print the separator in expanded mode and then re-measure if the item now
                        // fits in the next iteration of the outer loop.
                        break FillPairLayout::ItemFlatSeparatorExpanded;
                    }
                }
            } else {
                // Neither item nor separator fit, print both in expanded mode.
                FillPairLayout::Expanded
            };

            measurer.finish();

            // Print all pairs that fit in flat mode.
            for _ in 0..flat_pairs {
                self.print_fill_item(
                    queue,
                    stack,
                    indent_stack,
                    args.with_print_mode(PrintMode::Flat),
                    PrintMode::Flat,
                )?;
                self.print_fill_separator(
                    queue,
                    stack,
                    indent_stack,
                    args.with_print_mode(PrintMode::Flat),
                )?;
            }

            let item_mode = match last_pair_layout {
                FillPairLayout::Flat | FillPairLayout::ItemFlatSeparatorExpanded => PrintMode::Flat,
                FillPairLayout::Expanded => PrintMode::Expanded,
                FillPairLayout::ItemMaybeFlat => {
                    let mut measurer = FitsMeasurer::new_flat(queue, stack, self);
                    // SAFETY: That the item fits is guaranteed by `ItemMaybeFlat`.
                    // Re-measuring is required to get the measurer in the correct state for measuring the separator.
                    assert!(measurer.fill_item_fits()?);
                    let separator_fits = measurer.fill_separator_fits(PrintMode::Expanded)?;
                    measurer.finish();

                    if separator_fits { PrintMode::Flat } else { PrintMode::Expanded }
                }
            };

            let separator_mode = match last_pair_layout {
                FillPairLayout::Flat => PrintMode::Flat,
                FillPairLayout::ItemFlatSeparatorExpanded
                | FillPairLayout::Expanded
                | FillPairLayout::ItemMaybeFlat => PrintMode::Expanded,
            };

            self.print_fill_item(
                queue,
                stack,
                indent_stack,
                args.with_print_mode(item_mode),
                separator_mode,
            )?;

            if matches!(queue.top(), Some(FormatElement::Tag(Tag::StartEntry))) {
                // Push a new stack frame with print mode `Flat` for the case where the separator gets printed in expanded mode
                // but does contain a group to ensure that the group will measure "fits" with the "flat" versions of the next item/separator.
                // (Sibling of the single-shot separator-mode hint in [Self::print_fill_item]:
                // this one covers walks escaping the separator, optimistically flat for all following entries;
                // the hint covers walks escaping the item, with the decided mode for exactly its separator.)
                stack.push(TagKind::Fill, args.with_print_mode(PrintMode::Flat));
                self.print_fill_separator(
                    queue,
                    stack,
                    indent_stack,
                    args.with_print_mode(separator_mode),
                )?;
                stack.pop(TagKind::Fill)?;
            }
        }

        self.state.fill_separator_mode = saved_fill_separator_mode;

        if queue.top() == Some(&FormatElement::Tag(Tag::EndFill)) {
            Ok(())
        } else {
            invalid_end_tag(TagKind::Fill, stack.top_kind())
        }
    }

    /// Semantic alias for [Self::print_entry] for fill items.
    ///
    /// `separator_mode` is the print mode the fill has already decided for the separator following this item;
    /// it is exposed through [PrinterState::fill_separator_mode] for the duration of the item,
    /// so that a fits measurement escaping the item's entry measures the separator as
    /// it will actually print instead of with the fill's own (expanded) mode.
    ///
    /// This mirrors Prettier, which pushes the decided separator command onto its command stack before printing the item,
    /// where a `shouldRemeasure` fits walk finds it.
    /// Without this, a flat-decided JSX whitespace separator (`if_group_breaks(["{\" \"}", ...])`) would materialize its expanded-only content
    /// during the walk and over-count the width, expanding a group that the fill already measured to fit (issue #21916).
    /// A frame-based version (like the `Fill(Flat)` wrapper around the expanded separator below) cannot express this:
    /// a frame's mode would also apply to every entry beyond the separator, while the decided mode holds for exactly one entry.
    fn print_fill_item(
        &mut self,
        queue: &mut PrintQueue<'a>,
        stack: &mut PrintCallStack,
        indent_stack: &mut PrintIndentStack,
        args: PrintElementArgs,
        separator_mode: PrintMode,
    ) -> PrintResult<()> {
        self.state.fill_separator_mode = Some(separator_mode);
        let result = self.print_entry(queue, stack, indent_stack, args);
        self.state.fill_separator_mode = None;
        result
    }

    /// Semantic alias for [Self::print_entry] for fill separators.
    fn print_fill_separator(
        &mut self,
        queue: &mut PrintQueue<'a>,
        stack: &mut PrintCallStack,
        indent_stack: &mut PrintIndentStack,
        args: PrintElementArgs,
    ) -> PrintResult<()> {
        self.print_entry(queue, stack, indent_stack, args)
    }

    /// Fully print an element (print the element itself and all its descendants)
    ///
    /// Unlike [`Self::print_element`], this function ensures the entire element has
    /// been printed when it returns and the queue is back to its original state
    fn print_entry(
        &mut self,
        queue: &mut PrintQueue<'a>,
        stack: &mut PrintCallStack,
        indent_stack: &mut PrintIndentStack,
        args: PrintElementArgs,
    ) -> PrintResult<()> {
        // A leaf alone (the words and separators of a filled paragraph):
        // printed without the entry frame and the walk
        if let Some(element) = queue.single_element_entry()
            && self.print_leaf(element, args.mode())
        {
            queue.skip_single_element_entry();
            return Ok(());
        }

        let start_entry = queue.top();

        if !matches!(start_entry, Some(&FormatElement::Tag(Tag::StartEntry))) {
            return invalid_start_tag(TagKind::Entry, start_entry);
        }

        let mut depth = 0;

        while let Some(element) = queue.pop() {
            match element {
                FormatElement::Tag(Tag::StartEntry) => {
                    // Handle the start of the first element by pushing the args on the stack.
                    if depth == 0 {
                        depth = 1;
                        stack.push(TagKind::Entry, args);
                        continue;
                    }

                    depth += 1;
                }
                FormatElement::Tag(Tag::EndEntry) => {
                    depth -= 1;
                    // Reached the end entry, pop the entry from the stack and return.
                    if depth == 0 {
                        stack.pop(TagKind::Entry)?;
                        return Ok(());
                    }
                }
                _ => {
                    // Fall through
                }
            }

            self.print_element(stack, indent_stack, queue, element)?;
        }

        invalid_end_tag(TagKind::Entry, stack.top_kind())
    }

    /// Prints `indention` (prefix chain, indent levels, align spaces) and adds its width to the current line.
    #[inline]
    fn print_indention(&mut self, indention: Indention) {
        if indention.is_empty() {
            return;
        }
        self.state.line_width +=
            indention.width(&self.state.prefix_nodes, self.options.indent_width());
        if indention.prefix.is_some() {
            self.emit_prefix_chain(indention, false);
        }
        self.emit_level_and_align(indention);
    }

    /// Writes `indention`'s prefix chain up to and including its last prefix
    /// (`trim_last`: up to its last visible one, without its trailing whitespace;
    /// the space prefixes after it are trailing whitespace too).
    /// Width is the caller's business.
    fn emit_prefix_chain(&mut self, indention: Indention, trim_last: bool) {
        let node =
            PrefixNode::get(&self.state.prefix_nodes, indention.prefix.expect("has a prefix"));
        if trim_last && node.prefix.is_spaces() {
            if node.before.prefix.is_some() {
                self.emit_prefix_chain(node.before, true);
            }
            return;
        }
        if node.before.prefix.is_some() {
            self.emit_prefix_chain(node.before, false);
        }
        self.emit_level_and_align(node.before);
        let prefix = node.prefix.text();
        self.state.buffer.print_str(if trim_last { prefix.trim_end() } else { prefix });
    }

    #[inline]
    fn emit_level_and_align(&mut self, indention: Indention) {
        self.state.buffer.print_indent(indention.level as usize);
        for _ in 0..indention.align {
            // SAFETY: `' '` is an valid ASCII character
            unsafe {
                self.state.buffer.print_byte_unchecked(b' ');
            }
        }
    }

    /// Ends the current line; `next` becomes the pending indention of the new one.
    ///
    /// Ending an EMPTY line inside `prefix_align` still prints its prefixes, up to the last visible one trimmed:
    /// Prettier writes the whole indention at every newline and trims trailing whitespace at the next,
    /// so a blank line in a blockquote is `>`.
    /// The levels / aligns after the last prefix are that whitespace.
    /// A literal line ending an empty line goes through here too.
    #[inline]
    fn print_line_break(&mut self, next: Indention) {
        if self.state.line_width == 0 && self.state.pending_indent.prefix.is_some() {
            self.emit_prefix_chain(self.state.pending_indent, true);
        }
        self.print_char('\n');
        self.state.pending_indent = next;
    }

    /// `indention` with each prefix opened after `kept` (a host frame's) as spaces of its width:
    /// a host part's lines are the host's, the child's `> ` no part of them.
    /// Prefixes up to `kept` and the levels and aligns stay; a spaces prefix stays itself.
    /// A chain without `kept` (a child dedented below the frame's indention, which no emitter does) has all its prefixes spaced.
    // PERF: A part inside a child's prefix adds nodes to the prefix arena on every print; parts are rare.
    fn spaced_prefixes(&mut self, indention: Indention, kept: Option<PrefixId>) -> Indention {
        let Some(id) = indention.prefix.filter(|&id| Some(id) != kept) else {
            return indention;
        };
        let node = PrefixNode::get(&self.state.prefix_nodes, id);
        let before = self.spaced_prefixes(node.before, kept);
        if node.prefix.is_spaces() && before == node.before {
            return indention;
        }
        let width = text_width(node.prefix.text(), self.options.indent_width()) as usize;
        // `before` is flushed already (it was when the prefix was added), so `set_prefix` keeps it as is
        let indent_style = self.options.indent_style();
        let chain = Prefix::spaces(width).fold(before, |chain, spaces| {
            chain.set_prefix(spaces, &mut self.state.prefix_nodes, indent_style)
        });
        Indention { prefix: chain.prefix, ..indention }
    }

    /// Prettier's literal line (`doc.literal` in `printDocToString`):
    /// the pending space after content materializes as-is (a literal line never trims),
    /// the newline always prints (even on an empty line), and the next line starts at `root`.
    /// The root indention stays PENDING, and so does an empty line's indention, which no content claims:
    /// it is not written (a blockquote's `>` trimmed, as [Self::print_line_break] prints it).
    /// Prettier writes both and trims neither (see the [crate::builders::literal_line_break] divergence notes).
    fn print_literal_line(&mut self, root: Indention) {
        if self.state.line_width > 0 {
            self.flush_pending_indention_and_space();
        }
        self.print_line_break(root);
        self.state.has_empty_line = false;
    }

    /// Prints an element that needs nothing but the print mode:
    /// a text, or a soft line in flat mode.
    /// Returns `false` for any other element, left to [`Self::print_element`].
    #[inline(always)]
    fn print_leaf(&mut self, element: &'a FormatElement, mode: PrintMode) -> bool {
        match element {
            FormatElement::Token { text } => self.print_text(Text::Token(text)),
            FormatElement::Text { text, width } => {
                // A flat group was measured up to the first newline only (`fits_text`),
                // what follows is measured again, as after a hard line
                if mode.is_flat() && width.is_multiline() {
                    self.state.measured_group_fits = false;
                }
                self.print_text(Text::Text { text, width: *width });
            }
            FormatElement::Line(LineMode::SoftOrSpace) if mode.is_flat() => {
                if self.state.line_width > 0 {
                    self.state.pending_space = true;
                }
            }
            FormatElement::Line(LineMode::Soft) if mode.is_flat() => {}
            _ => return false,
        }
        true
    }

    /// Materializes the pending indention and pending space before printing visible content.
    #[inline]
    fn flush_pending_indention_and_space(&mut self) {
        let pending_indent = std::mem::take(&mut self.state.pending_indent);
        self.print_indention(pending_indent);

        if self.state.pending_space {
            // SAFETY: `' '` is an valid ASCII character
            unsafe {
                self.state.buffer.print_byte_unchecked(b' ');
            }
            self.state.pending_space = false;
            self.state.line_width += 1;
        }
    }

    /// Prints a wrapping [FormatElement::TailwindClass]'s classes:
    /// flat on one line, or, expanded, as many per line as fit (as a `fill` of them does),
    /// with the rest of the line (what follows the classes up to the next line break: the delimiter, a `,`)
    /// measured after the last class: it moves down when the rest would overflow.
    /// Out of line and cold, like [`FitsMeasurer::fits_wrapped_class_list`].
    #[cold]
    #[inline(never)]
    fn print_wrapped_class_list(
        &mut self,
        text: &'a str,
        mode: PrintMode,
        indention: Indention,
        queue: &PrintQueue<'a>,
        stack: &PrintCallStack,
    ) -> PrintResult<()> {
        let indent_width = self.options.indent_width;
        if mode.is_flat() {
            let mut first = true;
            for class in text.split_ascii_whitespace() {
                if !first {
                    self.state.pending_space = true;
                }
                first = false;
                self.print_text(Text::Text {
                    text: class,
                    width: TextWidth::from_text(class, indent_width),
                });
            }
            return Ok(());
        }

        let print_width = usize::from(self.options.print_width);
        let mut classes = text.split_ascii_whitespace().peekable();
        let mut first = true;
        while let Some(class) = classes.next() {
            let width = TextWidth::from_text(class, indent_width);
            if !first {
                let line_width = self.state.line_width + 1 + width.value() as usize;
                let fits = line_width <= print_width
                    && (classes.peek().is_some()
                        || self.rest_fits_after(line_width, queue, stack)?);
                if fits {
                    self.state.pending_space = true;
                } else {
                    self.print_line_break(indention);
                    self.state.has_empty_line = false;
                }
            }
            first = false;
            self.print_text(Text::Text { text: class, width });
        }
        Ok(())
    }

    /// Whether the rest of the queue fits on the line up to its next line break,
    /// the line being `line_width` wide so far.
    fn rest_fits_after(
        &mut self,
        line_width: usize,
        queue: &PrintQueue<'a>,
        stack: &PrintCallStack,
    ) -> PrintResult<bool> {
        let (saved_width, saved_space) = (self.state.line_width, self.state.pending_space);
        self.state.line_width = line_width;
        self.state.pending_space = false;
        let fits = self.fits(queue, stack);
        self.state.line_width = saved_width;
        self.state.pending_space = saved_space;
        fits
    }

    fn print_text(&mut self, text: Text) {
        // A `Text` starting with a newline at a line start would write the pending indention here (trailing whitespace):
        // none is known (none in the fixtures nor in a wide real-world corpus)
        self.flush_pending_indention_and_space();

        match text {
            Text::Token(text) => {
                self.state.buffer.print_str_short(text);
                self.state.line_width += text.len();
            }
            Text::Text { text, width } => {
                if width.is_multiline() {
                    let line_break_position = text.find('\n').unwrap_or(text.len());
                    let (first_line, remaining) = text.split_at(line_break_position);
                    self.state.buffer.print_str_short(first_line);
                    self.state.line_width += width.value() as usize;
                    // Inside an `embedded_root`, each newline is a literal line to the embedding's indention,
                    // elsewhere it prints as is (column 0)
                    if let Some(root) = self.state.text_root() {
                        for line in remaining.split('\n').skip(1) {
                            self.print_literal_line(root);
                            if !line.is_empty() {
                                self.flush_pending_indention_and_space();
                                for char in line.chars() {
                                    self.print_char(char);
                                }
                            }
                        }
                    } else {
                        for char in remaining.chars() {
                            self.print_char(char);
                        }
                    }
                } else {
                    self.state.buffer.print_str_short(text);
                    self.state.line_width += width.value() as usize;
                }
            }
        }

        self.state.has_empty_line = false;
    }

    fn print_char(&mut self, char: char) {
        if char == '\n' {
            // SAFETY: `line_ending` is one of `\n`, `\r\n` or `\r`, all valid ASCII sequences
            unsafe {
                self.state.buffer.print_bytes_unchecked(self.options.line_ending.as_bytes());
            }

            self.state.line_width = 0;
        } else {
            let char_width = if char == '\t' {
                // SAFETY: `'\t'` is an valid ASCII character
                unsafe {
                    self.state.buffer.print_byte_unchecked(b'\t');
                }
                self.options.indent_width().value() as usize
            } else {
                self.state.buffer.print_char(char);
                char.width().unwrap_or(0)
            };

            self.state.line_width += char_width;
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum FillPairLayout {
    /// The item, separator, and next item fit. Print the first item and the separator in flat mode.
    Flat,

    /// The item and separator fit but the next element does not. Print the item in flat mode and
    /// the separator in expanded mode.
    ItemFlatSeparatorExpanded,

    /// The item does not fit. Print the item and any potential separator in expanded mode.
    Expanded,

    /// The item fits but the separator does not in flat mode. If the separator fits in expanded mode then
    /// print the item in flat and the separator in expanded mode, otherwise print both in expanded mode.
    ItemMaybeFlat,
}

/// The flat summary of `group`, if `current` holds its content up to its end tag.
///
/// A summary's length counts the group's content in the slice it was written in.
/// The queue only ever holds that slice from right after the start tag on (or a shorter prefix of it),
/// or the one-element slices of a flushed line suffix, so finding the end tag `len` elements on is enough:
/// in a prefix the end tag is there or out of reach, and a one-element slice only passes for an empty group.
#[inline]
fn flat_in_place(group: &Group, current: &[FormatElement]) -> Option<(Flat, usize)> {
    group.flat().filter(|&(_, len)| ends_group_at(current, 0, len))
}

/// The index after the end of the conditional content whose start tag is right before `start`.
/// A conditional content in a group with a flat summary ends in its slice, as builders write it.
fn end_of_left_out(elements: &[FormatElement], start: usize) -> usize {
    let mut depth = 1usize;
    let mut i = start;
    while depth > 0
        && let Some(element) = elements.get(i)
    {
        i += 1;
        match element {
            FormatElement::Tag(Tag::StartConditionalContent(_)) => depth += 1,
            FormatElement::Tag(Tag::EndConditionalContent) => depth -= 1,
            _ => {}
        }
    }
    debug_assert_eq!(depth, 0, "a conditional content does not end in its slice");
    i
}

/// Printer state that is global to all elements.
/// Stores the result of the print operation (buffer and mappings) and at what
/// position the printer currently is.
#[derive(Default, Debug)]
struct PrinterState<'a> {
    buffer: CodeBuffer,
    pending_indent: Indention,
    pending_space: bool,
    measured_group_fits: bool,
    /// The already-decided print mode of the separator following the fill item that is currently being printed,
    /// set by [Printer::print_fill_item] so that a fits measurement escaping the item's entry measures the separator
    /// as it will actually print (Prettier keeps the decided separator command on its command stack, where its `fits` walk finds it).
    /// `None` outside of fill item printing.
    ///
    /// Known limitation: the hint is one fill level deep (`print_fill_entries` saves and clears the outer value around a nested fill).
    /// A walk that leaves the printed fill entirely and continues into an outer fill's entries measures
    /// that fill's separator with the fill frame's own mode again;
    /// covering any depth would need Prettier's full command-stack shape.
    fill_separator_mode: Option<PrintMode>,
    line_width: usize,
    has_empty_line: bool,
    line_suffixes: LineSuffixes<'a>,
    group_modes: GroupModes,
    analyzer: Analyzer<'a>,
    // Re-used queue to measure if a group fits. Optimisation to avoid re-allocating a new
    // vec everytime a group gets measured
    fits_stack: Vec<StackFrame>,
    fits_queue: Vec<&'a [FormatElement<'a>]>,
    /// Every `prefix_align` entered so far (see [Indention]).
    prefix_nodes: Vec<PrefixNode>,
    /// Sorted Tailwind CSS classes for lookup during printing
    sorted_tailwind_classes: &'a [String],
    /// Per open `mark_as_root`: the innermost `embedded_root`'s indention,
    /// where a newline inside a `Text` resumes (see [Tag::StartMarkAsRoot])
    text_roots: Vec<Option<Indention>>,
    /// Per open `host_frame`: the host's roots there (see [Tag::StartHostFrame])
    host_frames: Vec<HostFrame>,
    /// Per open `host_part`: the buffer's length at its start
    host_part_starts: Vec<usize>,
}

/// The roots where a host writes a child's IR, which the host's parts in it resolve against.
#[derive(Copy, Clone, Debug)]
struct HostFrame {
    /// The host's dispatch depth
    depth: u8,
    root: Indention,
    text_root: Option<Indention>,
    /// The innermost prefix there: the prefixes opened after it are the child's
    prefix: Option<PrefixId>,
}

impl<'a> PrinterState<'a> {
    /// The innermost `embedded_root`'s indention, where a newline inside a `Text` resumes
    fn text_root(&self) -> Option<Indention> {
        self.text_roots.last().copied().flatten()
    }

    pub fn new(buffer: CodeBuffer, sorted_tailwind_classes: &'a [String]) -> Self {
        Self {
            buffer,
            sorted_tailwind_classes,
            // Initialize `measured_group_fits` to true to indicate that groups are initially assumed to fit.
            measured_group_fits: true,
            ..Default::default()
        }
    }
}
/// Tracks the mode in which groups with ids are printed. Stores the groups at `group.id()` index.
/// This is based on the assumption that the group ids for a single document are dense.
#[derive(Debug, Default)]
struct GroupModes(Vec<Option<PrintMode>>);

impl GroupModes {
    fn insert_print_mode(&mut self, group_id: GroupId, mode: PrintMode) {
        let index = u32::from(group_id) as usize;

        if self.0.len() <= index {
            self.0.resize(index + 1, None);
        }

        self.0[index] = Some(mode);
    }

    fn get_print_mode(&self, group_id: GroupId) -> Option<PrintMode> {
        let index = u32::from(group_id) as usize;
        self.0.get(index).and_then(|option| option.as_ref().copied())
    }

    fn unwrap_print_mode(&self, group_id: GroupId, next_element: &FormatElement) -> PrintMode {
        self.get_print_mode(group_id).unwrap_or_else(|| {
            panic!("Expected group with id {group_id:?} to exist but it wasn't present in the document. Ensure that a group with such a document appears in the document before the element {next_element:?}.")
        })
    }
}

/// The indention of a line: `level` indent levels, `align` spaces,
/// and before them (when `prefix` is set) the chain of `prefix_align` strings in effect,
/// each preceded by the indention it was added to.
///
/// `Copy`, so the stacks and the pending indent copy it freely;
/// a prefix chain is one index into [PrinterState::prefix_nodes], created by the `StartPrefix` tag only.
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
struct Indention {
    /// Indent levels after the last prefix (all of them when there is none).
    level: u16,
    /// Align spaces after the last prefix.
    align: u8,
    /// How many `align` tags contributed to `align`
    /// (each becomes one tab in tab mode, see [Self::flush_align]).
    align_count: u8,
    /// The innermost `prefix_align` in effect.
    prefix: Option<PrefixId>,
}

/// Index + 1 into [PrinterState::prefix_nodes].
type PrefixId = std::num::NonZeroU32;

/// One `prefix_align` in effect.
#[derive(Copy, Clone, Debug)]
struct PrefixNode {
    /// What prints before the prefix: the indention the prefix was added to (its own chain included).
    before: Indention,
    prefix: Prefix,
}

impl PrefixNode {
    #[inline]
    fn get(nodes: &[PrefixNode], id: PrefixId) -> Self {
        nodes[id.get() as usize - 1]
    }
}

impl Indention {
    #[inline]
    const fn is_empty(self) -> bool {
        self.level == 0 && self.align == 0 && self.prefix.is_none()
    }

    /// In tab mode every `align` tag so far becomes one indent level
    /// (Prettier's `makeAlign`: aligns before an indent or a string align are flushed to tabs).
    fn flush_align(self, indent_style: IndentStyle) -> Self {
        if self.align > 0 && indent_style.is_tab() {
            Self {
                level: self.level + u16::from(self.align_count),
                align: 0,
                align_count: 0,
                ..self
            }
        } else {
            self
        }
    }

    /// Increments the level by one.
    fn increment_level(self, indent_style: IndentStyle) -> Self {
        let flushed = self.flush_align(indent_style);
        Self { level: flushed.level + 1, ..flushed }
    }

    /// Adds an `align` of `count` spaces to the current indention.
    fn set_align(self, count: NonZeroU8) -> Self {
        Self {
            align: self.align.saturating_add(count.get()),
            align_count: self.align_count.saturating_add(1),
            ..self
        }
    }

    /// Appends `prefix`: the current indention becomes what prints before it (`nodes` records that),
    /// and the new indention starts empty after it.
    fn set_prefix(
        self,
        prefix: Prefix,
        nodes: &mut Vec<PrefixNode>,
        indent_style: IndentStyle,
    ) -> Self {
        nodes.push(PrefixNode { before: self.flush_align(indent_style), prefix });
        let id = PrefixId::new(u32::try_from(nodes.len()).expect("prefix count fits u32"))
            .expect("nodes.len() > 0 after push");
        Self { prefix: Some(id), ..Self::default() }
    }

    /// Columns this indention occupies.
    #[inline]
    fn width(self, nodes: &[PrefixNode], indent_width: IndentWidth) -> usize {
        let own = self.level as usize * indent_width.value() as usize + self.align as usize;
        match self.prefix {
            None => own,
            Some(id) => own + Self::chain_width(nodes, id, indent_width),
        }
    }

    // PERF: Out of line so that `width` -> `fits_text` (every measured token),
    // stays small enough to be inlined into `fits`.
    #[inline(never)]
    fn chain_width(nodes: &[PrefixNode], id: PrefixId, indent_width: IndentWidth) -> usize {
        let node = PrefixNode::get(nodes, id);
        let own =
            node.before.level as usize * indent_width.value() as usize + node.before.align as usize;
        let before = node.before.prefix.map_or(0, |id| Self::chain_width(nodes, id, indent_width));
        before + own + text_width(node.prefix.text(), indent_width) as usize
    }
}

#[must_use = "FitsMeasurer must be finished."]
struct FitsMeasurer<'a, 'print> {
    state: FitsState<'print>,
    queue: FitsQueue<'a, 'print>,
    stack: FitsCallStack<'print>,
    printer: &'print mut Printer<'a>,
    must_be_flat: bool,
    /// Copy of [PrinterState::fill_separator_mode]:
    /// the decided print mode for the separator entry following the fill item the measurement starts in.
    /// Consumed (single-shot) by the first `StartEntry` the walk sees at the printed fill's own level, see [Self::fits_element].
    fill_separator_mode: Option<PrintMode>,
    /// Number of `StartFill` tags entered during this measurement.
    /// The separator mode above only applies to entries of the fill the printer is currently printing (depth 0),
    /// not to entries of nested fills the walk enters on its own.
    fill_depth: u32,
}

impl<'a, 'print> FitsMeasurer<'a, 'print> {
    fn new_flat(
        print_queue: &'print PrintQueue<'a>,
        print_stack: &'print PrintCallStack,
        printer: &'print mut Printer<'a>,
    ) -> Self {
        let mut measurer = Self::new(print_queue, print_stack, printer);
        measurer.must_be_flat = true;
        // Flat measurements are the fill's own pair measurements;
        // the separator-mode hint is only for measurements started while printing a fill item.
        measurer.fill_separator_mode = None;
        measurer
    }

    fn new(
        print_queue: &'print PrintQueue<'a>,
        print_stack: &'print PrintCallStack,
        printer: &'print mut Printer<'a>,
    ) -> Self {
        let saved_stack = std::mem::take(&mut printer.state.fits_stack);
        let saved_queue = std::mem::take(&mut printer.state.fits_queue);
        debug_assert_eq!(saved_stack.len(), 0);
        debug_assert_eq!(saved_queue.len(), 0);

        let fits_queue = FitsQueue::new(print_queue, saved_queue);
        let fits_stack = FitsCallStack::new(print_stack, saved_stack);

        let fits_state = FitsState {
            pending_indent: printer.state.pending_indent,
            // Already printed, so it counts like Prettier's `pos` even if it came from a `line`
            pending_space: printer.state.pending_space,
            pending_line_space: false,
            line_width: printer.state.line_width,
            has_line_suffix: printer.state.line_suffixes.has_pending(),
            sorted_tailwind_classes: printer.state.sorted_tailwind_classes,
        };

        let fill_separator_mode = printer.state.fill_separator_mode;

        Self {
            state: fits_state,
            queue: fits_queue,
            stack: fits_stack,
            must_be_flat: false,
            fill_separator_mode,
            fill_depth: 0,
            printer,
        }
    }

    /// Tests if it's possible to print the content of the queue up to the first hard line break
    /// or the end of the document on a single line without exceeding the line width.
    fn fits<P>(&mut self, predicate: &mut P) -> PrintResult<bool>
    where
        P: FitsEndPredicate,
    {
        while let Some(element) = self.queue.pop() {
            match self.fits_element(element)? {
                Fits::Yes => return Ok(!self.overflows()),
                Fits::No => return Ok(false),
                Fits::Maybe => {
                    // A fill entry ends but the line goes on: the measurement of the next entry
                    // counts a pending `Space` once text follows, like Prettier measuring
                    // `[content, separator, next content]` together
                    if predicate.is_end(element)? {
                        return Ok(self.fits_at_entry_end());
                    }
                }
            }
        }

        Ok(!self.overflows())
    }

    /// Like Prettier's `fits` loop head (`remainingWidth >= 0`),
    /// checked at every `Fits::Yes` exit except a fill entry boundary (see `fits`):
    /// a line that already overflows never fits, even if no text was measured.
    /// A pending `Space` counts, a pending `line` space does not.
    fn overflows(&self) -> bool {
        self.state.line_width + usize::from(self.state.pending_space)
            > usize::from(self.options().print_width)
    }

    /// The check at a fill entry boundary whose line goes on (see `fits`):
    /// unlike [`Self::overflows`], a pending `Space` is left for the next entry to count.
    fn fits_at_entry_end(&self) -> bool {
        self.state.line_width <= usize::from(self.options().print_width)
    }

    /// Tests if the content of a `Fill` item fits in [PrintMode::Flat].
    ///
    /// Returns `Err` if the top element of the queue is not a [Tag::StartEntry]
    /// or if the document has any mismatching start/end tags.
    fn fill_item_fits(&mut self) -> PrintResult<bool> {
        self.fill_entry_fits(PrintMode::Flat)
    }

    /// Tests if the content of a `Fill` separator fits with `mode`.
    ///
    /// Returns `Err` if the top element of the queue is not a [Tag::StartEntry]
    /// or if the document has any mismatching start/end tags.
    fn fill_separator_fits(&mut self, mode: PrintMode) -> PrintResult<bool> {
        self.fill_entry_fits(mode)
    }

    /// Tests if the elements between the [Tag::StartEntry] and [Tag::EndEntry]
    /// of a fill item or separator fits with `mode`.
    ///
    /// Returns `Err` if the queue isn't positioned at a [Tag::StartEntry] or if
    /// the matching [Tag::EndEntry] is missing.
    fn fill_entry_fits(&mut self, mode: PrintMode) -> PrintResult<bool> {
        if let Some(fits) = self.simple_fill_entry_fits(mode) {
            return Ok(fits);
        }

        let start_entry = self.queue.top();

        if !matches!(start_entry, Some(&FormatElement::Tag(Tag::StartEntry))) {
            return invalid_start_tag(TagKind::Entry, start_entry);
        }

        self.stack.push(TagKind::Fill, self.stack.top().with_print_mode(mode));
        let mut predicate = SingleEntryPredicate::default();
        let fits = self.fits(&mut predicate)?;

        if predicate.is_done() {
            self.stack.pop(TagKind::Fill)?;
        }

        Ok(fits)
    }

    /// [`Self::fill_entry_fits`] of an entry holding a leaf alone (see [`Self::fits_leaf`]),
    /// like the words and separators of a filled paragraph: the same measurement, without the frames and the walk.
    /// `None` for any other entry.
    ///
    /// It restates the exits of [`Self::fits`] for one element: `Fits::No` ends the measurement,
    /// `Fits::Maybe` is checked at the end of the entry.
    /// `Fits::Yes` (a multi-line text when not `must_be_flat`) is left to the walk.
    /// The `StartEntry` arm of [`Self::fits_element`] is skipped too,
    /// which is fine as `fill_separator_mode` is always `None` while a fill measures its entries.
    fn simple_fill_entry_fits(&mut self, mode: PrintMode) -> Option<bool> {
        debug_assert!(self.fill_separator_mode.is_none());
        if !self.must_be_flat {
            return None;
        }
        let element = self.queue.single_element_entry()?;
        let fits = self.fits_leaf(element, mode)?;
        self.queue.skip_single_element_entry();
        Some(fits == Fits::Maybe && self.fits_at_entry_end())
    }

    /// Measures an element that needs nothing but the print mode:
    /// a text, or a soft line measured flat.
    /// Returns `None` for any other element, left to [`Self::fits_element`].
    #[inline(always)]
    fn fits_leaf(&mut self, element: &'a FormatElement, mode: PrintMode) -> Option<Fits> {
        match element {
            FormatElement::Token { text } => Some(self.fits_text(Text::Token(text))),
            FormatElement::Text { text, width } => {
                Some(self.fits_text(Text::Text { text, width: *width }))
            }
            FormatElement::Line(LineMode::SoftOrSpace) if mode.is_flat() => {
                self.state.pending_line_space = true;
                Some(Fits::Maybe)
            }
            FormatElement::Line(LineMode::Soft) if mode.is_flat() => Some(Fits::Maybe),
            _ => None,
        }
    }

    /// Tests if the passed element fits on the current line or not.
    // LLVM considers this dispatcher too large to inline heuristically, but the fitting loop calls
    // it for every visited format element.
    #[inline(always)]
    fn fits_element(&mut self, element: &'a FormatElement) -> PrintResult<Fits> {
        use Tag::{
            EndAlign, EndConditionalContent, EndDedent, EndEntry, EndFill, EndGroup, EndHostFrame,
            EndHostPart, EndIndent, EndIndentIfGroupBreaks, EndLabelled, EndLineSuffix,
            EndMarkAsRoot, EndPrefix, StartAlign, StartConditionalContent, StartDedent, StartEntry,
            StartFill, StartGroup, StartHostFrame, StartHostPart, StartIndent,
            StartIndentIfGroupBreaks, StartLabelled, StartLineSuffix, StartMarkAsRoot, StartPrefix,
        };

        let args = self.stack.top();

        match element {
            FormatElement::Space => {
                if self.state.line_width > 0 {
                    self.state.pending_space = true;
                }
            }
            // A text, or a soft line measured flat, is measured by `fits_leaf`;
            // any other line fits.
            FormatElement::Token { .. } | FormatElement::Text { .. } | FormatElement::Line(_) => {
                // In flat mode, content that _directly_ contains a hard or empty
                // line is considered to fit when a hard break is reached, since that
                // break is always going to exist, regardless of the print mode.
                // This is particularly important for `Fill` entries, where _ungrouped_
                // content that contains hard breaks shouldn't force the surrounding
                // elements to also expand. Example:
                //   [
                //     -1, -2, 3
                //     // leading comment
                //     -4, -5, -6
                //   ]
                // Here, `-4` contains a hardline because of the leading comment, but that
                // doesn't cause the element (`-4`) nor the separator (`,`) to print in
                // expanded mode, allowing the rest of the elements to fill in. If this
                // _did_ respect `must_be_flat` and returned `Fits::No` instead, the result
                // would put the `-4` on its own line, which is not preferable (at least,
                // it doesn't match Prettier):
                //   [
                //     -1, -2, 3
                //     // leading comment
                //     -4,
                //     -5, -6
                //   ]
                // The perception here is that most comments inline for fills are used to
                // separate _groups_ rather than to single out an individual element.
                //
                // The alternative case is when the fill entry is grouped, in which case
                // this fit returns `Yes`, but the parent group is already known to
                // expand _because_ of this hard line, and so the fill entry and separator
                // are automatically printed in expanded mode anyway, and this fit check
                // has no bearing on that (so it doesn't need to care about flat or not):
                //   <div>
                //     <span a b>
                //       <Foo />
                //     </span>{" "}
                //     ({variable})
                //   </div>
                // Here the `<span>...</span>` _is_ grouped and contains a hardline, so it
                // is known to break and _not_ fit already because the check is performed
                // on the group. But within the group itself, the content with hardlines
                // (the `\n<Foo />\n`) _does_ fit, for the same logic in the first case.
                //
                // In expanded mode, any line fits.
                // This is reachable if the restQueue contains an element with mode expanded because Expanded
                // is what the mode's initialized to by default
                // This means, the printer is outside of the current element at this point and any
                // line break should be printed as regular line break -> Fits
                return Ok(self.fits_leaf(element, args.mode()).unwrap_or(Fits::Yes));
            }

            FormatElement::LineSuffixBoundary { ends_line } => {
                if self.state.has_line_suffix {
                    return Ok(if *ends_line && !args.mode().is_flat() {
                        Fits::Yes
                    } else {
                        Fits::No
                    });
                }
            }

            FormatElement::ExpandParent => {
                if self.must_be_flat {
                    return Ok(Fits::No);
                }
            }

            FormatElement::BestFitting(best_fitting) => {
                let slice = match args.mode() {
                    PrintMode::Flat => best_fitting.most_flat(),
                    PrintMode::Expanded => best_fitting.most_expanded(),
                };

                if !matches!(slice.first(), Some(FormatElement::Tag(Tag::StartEntry))) {
                    return invalid_start_tag(TagKind::Entry, slice.first());
                }

                self.queue.extend_back(slice);
            }

            FormatElement::Interned(content) => self.queue.extend_back(content),

            // Indention doesn't affect the measurement: the line width starts from the printer's
            // pending indention, and a line in expanded mode ends the measurement
            FormatElement::Tag(
                tag @ (StartIndent
                | StartDedent(_)
                | StartAlign(_)
                | StartPrefix(_)
                | StartIndentIfGroupBreaks(_)
                | StartMarkAsRoot(_)
                | StartHostFrame(_)
                | StartHostPart(_)
                | StartLabelled(_)),
            ) => {
                self.stack.push(tag.kind(), args);
            }

            FormatElement::Tag(StartGroup(group)) => {
                // In expanded mode, the group's own mode makes no difference
                if (args.mode().is_flat() || self.must_be_flat) && !group.is_computed() {
                    self.printer.state.analyzer.analyze_group(
                        group,
                        self.queue.current(),
                        self.queue.rest(),
                    );
                }

                if self.must_be_flat && !group.mode().is_flat() {
                    return Ok(Fits::No);
                }

                let group_mode =
                    if group.mode().is_flat() { args.mode() } else { PrintMode::Expanded };

                if let Some(id) = group.id() {
                    self.group_modes_mut().insert_print_mode(id, group_mode);
                }

                if group_mode.is_flat()
                    && let Some((flat, len)) = flat_in_place(group, self.queue.current())
                    && let Some(fits) = self.skip_flat_group(flat, len)
                {
                    return Ok(fits);
                }

                self.stack.push(TagKind::Group, args.with_print_mode(group_mode));
            }

            FormatElement::Tag(StartConditionalContent(condition)) => {
                let group_mode = match condition.group_id {
                    None => args.mode(),
                    Some(group_id) => {
                        self.group_modes().get_print_mode(group_id).unwrap_or_else(|| args.mode())
                    }
                };

                if group_mode == condition.mode {
                    self.stack.push(TagKind::ConditionalContent, args);
                } else {
                    self.queue.skip_content(TagKind::ConditionalContent);
                }
            }

            FormatElement::Tag(StartLineSuffix(LineSuffixMode { in_place: true, .. }))
                if !self.state.has_line_suffix =>
            {
                self.stack.push(TagKind::LineSuffix, args);
            }
            FormatElement::Tag(StartLineSuffix(_)) => {
                self.queue.skip_content(TagKind::LineSuffix);
                self.state.has_line_suffix = true;
            }

            FormatElement::Tag(tag @ StartFill) => {
                self.fill_depth += 1;
                self.stack.push(tag.kind(), args);
            }
            FormatElement::Tag(tag @ EndFill) => {
                if self.fill_depth == 0 {
                    // The walk left the fill whose item is currently being printed (the item was the last entry);
                    // the printer's separator-mode hint no longer applies.
                    self.fill_separator_mode = None;
                } else {
                    self.fill_depth -= 1;
                }
                self.stack.pop(tag.kind())?;
            }
            FormatElement::Tag(tag @ StartEntry) => {
                // A `StartEntry` seen while the top frame is the printed fill's own frame
                // (depth 0; the walk started inside the item, so its `EndEntry` has popped back to it)
                // is the first entry after that item:
                // its separator. Measure it with the print mode the printer has already decided for it,
                // exactly as it is going to be printed (single-shot, see [PrinterState::fill_separator_mode]).
                let args = if let Some(mode) = self.fill_separator_mode
                    && self.fill_depth == 0
                    && self.stack.top_kind() == Some(TagKind::Fill)
                {
                    self.fill_separator_mode = None;
                    args.with_print_mode(mode)
                } else {
                    args
                };
                self.stack.push(tag.kind(), args);
            }
            // `EndLineSuffix` is reached for one measured in place, and inside flushed line suffix content
            // (`flush_line_suffixes` pushes the frame and its end tag), so leave it like the printer does
            FormatElement::Tag(
                tag @ (EndLabelled
                | EndEntry
                | EndGroup
                | EndConditionalContent
                | EndIndent
                | EndDedent(_)
                | EndAlign
                | EndPrefix
                | EndIndentIfGroupBreaks(_)
                | EndMarkAsRoot
                | EndHostFrame
                | EndHostPart
                | EndLineSuffix),
            ) => {
                self.stack.pop(tag.kind())?;
            }
            FormatElement::TailwindClass { index, wrap } => {
                if let Some(text) = self.state.sorted_tailwind_classes.get(*index) {
                    if *wrap {
                        return Ok(self.fits_wrapped_class_list(text, args.mode()));
                    }
                    let width = TextWidth::from_text(text, self.options().indent_width);
                    return Ok(self.fits_text(Text::Text { text, width }));
                }
            }
            // Consumed by the host before printing; contributes no width here.
            FormatElement::EmbedPlaceholder(_) => {}
        }

        Ok(Fits::Maybe)
    }

    /// Measures the content of a group printed flat, which the queue starts with, by its flat summary,
    /// and skips it up to and including its end tag.
    /// `None` for a group holding a group with an id: nothing is skipped, and the caller measures it element by element.
    fn skip_flat_group(&mut self, flat: Flat, len: usize) -> Option<Fits> {
        // Walked, the measurement notes the mode of each group with an id in it (for the conditional content after it)
        if flat.nested_ids() {
            return None;
        }

        if flat.lead_space() && self.state.line_width > 0 {
            self.state.pending_space = true;
        }
        if flat.lead_line() {
            self.state.pending_line_space = true;
        }
        let mut fits = Fits::Maybe;
        if flat.width() > 0 {
            // Its texts as one
            fits = self.fits_text(Text::Text { text: "", width: TextWidth::single(flat.width()) });
            if fits == Fits::Maybe {
                self.state.pending_space = flat.trail_space();
                self.state.pending_line_space = flat.trail_line();
            }
        }
        self.queue.skip(len + 1);
        Some(fits)
    }

    /// Measures a wrapping [FormatElement::TailwindClass]: whole when flat;
    /// expanded, it breaks after its first class whenever the rest doesn't fit,
    /// as a soft line in an expanded `fill` would.
    /// Out of line and cold: it keeps `fits_element`, inlined into the measuring loop, small.
    #[cold]
    #[inline(never)]
    fn fits_wrapped_class_list(&mut self, text: &str, mode: PrintMode) -> Fits {
        if mode.is_flat() {
            let width = TextWidth::from_text(text, self.options().indent_width);
            return self.fits_text(Text::Text { text, width });
        }
        let mut classes = text.split_ascii_whitespace();
        let Some(first) = classes.next() else {
            return Fits::Maybe;
        };
        let width = TextWidth::from_text(first, self.options().indent_width);
        let fits = self.fits_text(Text::Text { text: first, width });
        if classes.next().is_some() && !matches!(fits, Fits::No) {
            return Fits::from(!self.must_be_flat);
        }
        fits
    }

    fn fits_text(&mut self, text: Text) -> Fits {
        let indent = std::mem::take(&mut self.state.pending_indent);
        self.state.line_width +=
            indent.width(&self.printer.state.prefix_nodes, self.options().indent_width());

        if std::mem::take(&mut self.state.pending_space)
            | std::mem::take(&mut self.state.pending_line_space)
        {
            self.state.line_width += 1;
        }

        match text {
            Text::Token(text) => {
                self.state.line_width += text.len();
            }
            Text::Text { text: _, width } => {
                self.state.line_width += width.value() as usize;

                // The width is checked at the `Fits::Yes` exit, see `overflows`
                if width.is_multiline() {
                    return Fits::from(!self.must_be_flat);
                }
            }
        }

        if self.overflows() {
            return Fits::No;
        }

        Fits::Maybe
    }

    fn finish(self) {
        let mut queue = self.queue.finish();
        queue.clear();
        self.printer.state.fits_queue = queue;

        let mut stack = self.stack.finish();
        stack.clear();
        self.printer.state.fits_stack = stack;
    }

    fn options(&self) -> &PrinterOptions {
        &self.printer.options
    }

    fn group_modes(&self) -> &GroupModes {
        &self.printer.state.group_modes
    }

    fn group_modes_mut(&mut self) -> &mut GroupModes {
        &mut self.printer.state.group_modes
    }
}

#[cold]
fn invalid_end_tag<R>(end_tag: TagKind, start_tag: Option<TagKind>) -> PrintResult<R> {
    Err(PrintError::InvalidDocument(match start_tag {
        None => InvalidDocumentError::StartTagMissing { kind: end_tag },
        Some(kind) => {
            InvalidDocumentError::StartEndTagMismatch { start_kind: end_tag, end_kind: kind }
        }
    }))
}

#[cold]
fn invalid_start_tag<R>(expected: TagKind, actual: Option<&FormatElement>) -> PrintResult<R> {
    let start = match actual {
        None => ActualStart::EndOfDocument,
        Some(FormatElement::Tag(tag)) => {
            if tag.is_start() {
                ActualStart::Start(tag.kind())
            } else {
                ActualStart::End(tag.kind())
            }
        }
        Some(_) => ActualStart::Content,
    };

    Err(PrintError::InvalidDocument(InvalidDocumentError::ExpectedStart {
        actual: start,
        expected_start: expected,
    }))
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Fits {
    // Element fits
    Yes,
    // Element doesn't fit
    No,
    // Element may fit, depends on the elements following it
    Maybe,
}

impl From<bool> for Fits {
    fn from(value: bool) -> Self {
        if value { Fits::Yes } else { Fits::No }
    }
}

/// State used when measuring if a group fits on a single line
#[derive(Debug)]
struct FitsState<'print> {
    pending_indent: Indention,
    /// A `Space`: like Prettier's `" "`, it counts even if no text follows it.
    pending_space: bool,
    /// A flat `soft_line_break_or_space`: like Prettier's `line`, it counts only once text follows it.
    pending_line_space: bool,
    has_line_suffix: bool,
    line_width: usize,
    sorted_tailwind_classes: &'print [String],
}

#[derive(Copy, Clone, Debug)]
enum Text<'a> {
    /// ASCII only text that contains no line breaks or tab characters.
    Token(&'a str),
    /// Arbitrary text. May contain `\n` line breaks, tab characters, or unicode characters.
    Text { text: &'a str, width: TextWidth },
}

#[cfg(test)]
mod tests {
    use oxc_allocator::{Allocator, ArenaVec};

    use crate::{
        Document, Format, FormatElement, FormatState, IndentStyle, LineEnding, LineMode,
        LineSuffixMode, PrintMode, Printed, Printer, PrinterOptions, SimpleFormatContext, Tag,
        TagKind, best_fitting,
        builders::{
            LineSuffixBoundary, align, block_indent, dedent, dedent_to_root, embedded_root,
            empty_line, exact_line_breaks, group, hard_line_break, host_frame, host_part,
            if_group_breaks, if_group_fits_on_line, indent, indent_if_group_breaks, line_suffix,
            line_suffix_boundary, literal_line_break, mark_as_root, prefix_align,
            soft_block_indent, soft_line_break, soft_line_break_or_space, space, space_align, text,
            token,
        },
        format_args,
        format_element::{
            Interned,
            flat::FlatTag,
            flat::without_summaries,
            tag::{Align, Condition, DedentMode, Group, LabelId, Prefix},
        },
        printer::PrintWidth,
        write,
    };

    /// Test-only context type alias.
    type TestContext<'a> = SimpleFormatContext<'a>;

    fn format_simple<'a, F>(allocator: &'a Allocator, root: &F) -> Printed
    where
        F: Format<'a, TestContext<'a>>,
    {
        format_simple_with_options(
            allocator,
            root,
            PrinterOptions {
                indent_style: IndentStyle::Space,
                indent_width: 2.try_into().unwrap(),
                line_ending: LineEnding::Lf,
                ..PrinterOptions::default()
            },
        )
    }

    /// A print width of 8, for the tests that need a narrow line.
    fn narrow_options() -> PrinterOptions {
        PrinterOptions {
            print_width: PrintWidth::new(8),
            indent_style: IndentStyle::Space,
            indent_width: 2.try_into().unwrap(),
            line_ending: LineEnding::Lf,
        }
    }

    fn format_simple_with_options<'a, F>(
        allocator: &'a Allocator,
        root: &F,
        options: PrinterOptions,
    ) -> Printed
    where
        F: Format<'a, TestContext<'a>>,
    {
        let context = SimpleFormatContext::default();
        let mut state = FormatState::new(context, allocator);
        let mut buffer = crate::Formatter::new(&mut state);
        root.fmt(&mut buffer);

        let elements = buffer.into_vec();
        let document = Document::new(elements, Vec::default());
        let printed = Printer::with_capacity(0, options.clone(), &[])
            .print(&document)
            .expect("Document to be valid");
        // Every test checks the fast paths of a group with a flat summary (the fits skip, `print_flat`):
        // printed again element by element, the output is the same
        let walked = without_summaries(|| Printer::with_capacity(0, options, &[]).print(&document))
            .expect("Document to be valid without flat summaries");
        assert_eq!(
            printed.as_code(),
            walked.as_code(),
            "printed differently by the flat summaries"
        );
        printed
    }

    #[test]
    fn exact_line_breaks_are_never_collapsed() {
        let allocator = Allocator::default();
        // Mid-line: the first break ends the line, the rest are blank lines
        let formatted =
            format_simple(&allocator, &format_args!(token("a"), exact_line_breaks(3), token("b")));
        assert_eq!("a\n\n\nb", formatted.as_code());
    }

    #[test]
    fn exact_line_breaks_print_from_the_start_of_a_line() {
        let allocator = Allocator::default();
        // From the start of a line every break becomes a blank line
        // (a hard_line_break would print nothing in this state).
        let formatted = format_simple(
            &allocator,
            &format_args!(token("a"), hard_line_break(), exact_line_breaks(1), token("b")),
        );
        assert_eq!("a\n\nb", formatted.as_code());
    }

    #[test]
    fn consecutive_exact_line_breaks_accumulate() {
        let allocator = Allocator::default();
        let formatted = format_simple(
            &allocator,
            &format_args!(token("a"), exact_line_breaks(2), exact_line_breaks(2), token("b")),
        );
        // 2 breaks (line ending + 1 blank), then 2 more blanks.
        assert_eq!("a\n\n\n\nb", formatted.as_code());
    }

    #[test]
    fn prefix_align_prints_the_prefix_on_every_new_line() {
        let allocator = Allocator::default();
        let formatted = format_simple(
            &allocator,
            &format_args!(
                token("> "),
                prefix_align(&"> ", &format_args!(token("a"), hard_line_break(), token("b"))),
                hard_line_break(),
                token("c")
            ),
        );
        // No prefix leaks onto the line after the tag
        assert_eq!("> a\n> b\nc", formatted.as_code());

        // A break ending the scope opens a prefixed line (a line's indention is its break's, see `indent`)
        let formatted = format_simple(
            &allocator,
            &format_args!(
                token("> "),
                prefix_align(&"> ", &format_args!(token("a"), hard_line_break())),
                token("b")
            ),
        );
        assert_eq!("> a\n> b", formatted.as_code());
    }

    #[test]
    fn prefix_align_keeps_its_order_with_align_and_indent() {
        let allocator = Allocator::default();
        let inner = test_format_with(|f| write!(f, [token("a"), hard_line_break(), token("b")]));
        let formatted = format_simple(
            &allocator,
            &format_args!(
                align(2, &prefix_align(&"> ", &inner)),
                hard_line_break(),
                prefix_align(&"> ", &align(2, &inner)),
                hard_line_break(),
                prefix_align(&"> ", &indent(&prefix_align(&"> ", &inner)))
            ),
        );
        assert_eq!("a\n  > b\na\n>   b\na\n>   > b", formatted.as_code());
    }

    #[test]
    fn space_align_stays_spaces_under_tabs() {
        let allocator = Allocator::default();
        let inner = test_format_with(|f| {
            write!(f, [token("a"), indent(&format_args!(hard_line_break(), token("b")))]);
        });
        let quoted = test_format_with(|f| {
            write!(
                f,
                [
                    token("> "),
                    prefix_align(&"> ", &format_args!(token("q"), empty_line(), token("r")))
                ]
            );
        });
        let options =
            PrinterOptions { indent_style: IndentStyle::Tab, ..PrinterOptions::default() };

        // `align` before an `indent` becomes a tab, `space_align` keeps its columns
        let result = format_simple_with_options(
            &allocator,
            &format_args!(
                align(2, &inner),
                hard_line_break(),
                space_align(2, &inner),
                hard_line_break(),
                space_align(2, &space_align(2, &inner))
            ),
            options.clone(),
        );
        assert_eq!("a\n\t\tb\na\n  \tb\na\n    \tb", result.as_code());

        // Before a prefix too; a blank line trims the spaces with the prefix
        let result = format_simple_with_options(
            &allocator,
            &format_args!(
                token("x"),
                space_align(2, &format_args!(hard_line_break(), quoted)),
                hard_line_break(),
                prefix_align(
                    &"> ",
                    &space_align(2, &format_args!(token("y"), empty_line(), token("z")))
                )
            ),
            options.clone(),
        );
        assert_eq!("x\n  > q\n  >\n  > r\ny\n>\n>   z", result.as_code());

        // Wider than one space run: the runs chain, no column is lost
        let result = format_simple_with_options(&allocator, &space_align(40, &inner), options);
        assert_eq!(format!("a\n{}\tb", " ".repeat(40)), result.as_code());
    }

    #[test]
    fn prefix_align_nests_and_survives_root_and_suffix_mechanics() {
        let allocator = Allocator::default();
        let body = test_format_with(|f| {
            write!(
                f,
                [
                    token("a"),
                    line_suffix(&token(" # c")),
                    hard_line_break(),
                    // The marked root keeps the prefixes: a literal line stays inside the quote
                    mark_as_root(&format_args!(
                        token("b"),
                        literal_line_break(),
                        dedent_to_root(&token("d")),
                        hard_line_break(),
                        token("e")
                    ))
                ]
            );
        });
        let formatted = format_simple(
            &allocator,
            &format_args!(
                token("> > "),
                prefix_align(&"> ", &prefix_align(&"> ", &body)),
                hard_line_break(),
                token("f")
            ),
        );
        assert_eq!("> > a # c\n> > b\n> > d\n> > e\nf", formatted.as_code());
    }

    #[test]
    fn prefix_align_blank_lines_keep_a_trimmed_prefix() {
        let allocator = Allocator::default();
        let formatted = format_simple(
            &allocator,
            &format_args!(
                token("> "),
                prefix_align(
                    &"> ",
                    &format_args!(
                        token("a"),
                        empty_line(),
                        token("b"),
                        exact_line_breaks(3),
                        token("c"),
                        hard_line_break(),
                        mark_as_root(&literal_line_break()),
                        token("d")
                    )
                ),
                empty_line(),
                token("e")
            ),
        );
        // Levels / aligns after the last prefix are trailing whitespace, trimmed like Prettier does;
        // a literal line ending an empty line trims them too (Prettier writes `> `).
        assert_eq!("> a\n>\n> b\n>\n>\n> c\n>\n> d\n\ne", formatted.as_code());
    }

    #[test]
    fn prefix_align_narrows_the_line_for_groups() {
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            write!(
                f,
                [
                    group(&format_args!(
                        token("aaaa"),
                        soft_line_break_or_space(),
                        token("bbbb"),
                        soft_line_break_or_space(),
                        token("cccc")
                    )),
                    hard_line_break(),
                    token("x")
                ]
            );
        });
        let options = PrinterOptions {
            print_width: PrintWidth::new(16),
            indent_style: IndentStyle::Space,
            indent_width: 2.try_into().unwrap(),
            line_ending: LineEnding::Lf,
        };
        // 14 columns fit alone, not behind a 4-column prefix
        let plain = format_simple_with_options(&allocator, &content, options.clone());
        assert_eq!("aaaa bbbb cccc\nx", plain.as_code());
        let prefixed = format_simple_with_options(
            &allocator,
            &format_args!(token("> > "), prefix_align(&"> > ", &content)),
            options,
        );
        assert_eq!("> > aaaa\n> > bbbb\n> > cccc\n> > x", prefixed.as_code());
    }

    #[test]
    fn prefix_align_in_tab_mode_flushes_the_align_before_it_only() {
        let allocator = Allocator::default();
        let inner = test_format_with(|f| write!(f, [token("a"), hard_line_break(), token("b")]));
        let formatted = format_simple_with_options(
            &allocator,
            &format_args!(
                align(2, &prefix_align(&"> ", &align(2, &inner))),
                hard_line_break(),
                indent(&inner)
            ),
            PrinterOptions {
                indent_style: IndentStyle::Tab,
                line_ending: LineEnding::Lf,
                ..PrinterOptions::default()
            },
        );
        // Prettier's `makeAlign`: aligns before a string align become tabs, the trailing one stays spaces
        assert_eq!("a\n\t>   b\na\n\tb", formatted.as_code());
    }

    #[test]
    fn exact_line_breaks_clear_the_pending_space() {
        let allocator = Allocator::default();
        let formatted = format_simple(
            &allocator,
            &format_args!(token("a"), space(), exact_line_breaks(1), token("b")),
        );
        assert_eq!("a\nb", formatted.as_code());
    }

    #[test]
    fn empty_line_after_mid_line_single_exact_break_adds_a_blank() {
        let allocator = Allocator::default();
        // Mid-line count=1 leaves no blank behind: the empty_line may still add one.
        let formatted = format_simple(
            &allocator,
            &format_args!(token("a"), exact_line_breaks(1), empty_line(), token("b")),
        );
        assert_eq!("a\n\nb", formatted.as_code());
    }

    #[test]
    fn empty_line_after_blank_leaving_exact_breaks_is_capped() {
        let allocator = Allocator::default();
        // Mid-line count=2 leaves a blank: the empty_line is capped.
        let formatted = format_simple(
            &allocator,
            &format_args!(token("a"), exact_line_breaks(2), empty_line(), token("b")),
        );
        assert_eq!("a\n\nb", formatted.as_code());

        // From the start of a line even count=1 leaves a blank
        // (no break is consumed as a line ending), so the empty_line is capped too.
        let formatted = format_simple(
            &allocator,
            &format_args!(
                token("a"),
                hard_line_break(),
                exact_line_breaks(1),
                empty_line(),
                token("b")
            ),
        );
        assert_eq!("a\n\nb", formatted.as_code());
    }

    #[test]
    fn exact_line_breaks_flush_pending_line_suffixes() {
        let allocator = Allocator::default();
        // The YAML shape `key: | # comment` + a blank-run block scalar: the pending
        // line suffix must flush onto the current line, not leak past the breaks.
        let formatted = format_simple(
            &allocator,
            &format_args!(
                token("a"),
                line_suffix(&format_args!(space(), token("# c"))),
                exact_line_breaks(2),
                token("b")
            ),
        );
        assert_eq!("a # c\n\nb", formatted.as_code());
    }

    #[test]
    fn hard_line_break_after_exact_line_breaks_is_absorbed() {
        let allocator = Allocator::default();
        let formatted = format_simple(
            &allocator,
            &format_args!(token("a"), exact_line_breaks(2), hard_line_break(), token("b")),
        );
        assert_eq!("a\n\nb", formatted.as_code());
    }

    #[test]
    fn exact_line_breaks_blank_lines_carry_no_indention() {
        let allocator = Allocator::default();
        let formatted = format_simple(
            &allocator,
            &format_args!(
                token("a"),
                block_indent(&format_args!(token("b"), exact_line_breaks(2), token("c"))),
                token("d")
            ),
        );
        assert_eq!("a\n  b\n\n  c\nd", formatted.as_code());
    }

    #[test]
    fn empty_line_without_expand_parent_keeps_the_group_flat() {
        let allocator = Allocator::default();
        let print = |second: &str| {
            format_simple(
                &allocator,
                &group(&format_args!(
                    token("["),
                    soft_block_indent(&format_args!(
                        token("a,"),
                        if_group_breaks(&empty_line().without_expand_parent()),
                        soft_line_break_or_space(),
                        text(second)
                    )),
                    token("]")
                )),
            )
            .as_code()
            .to_string()
        };

        // Fits: the blank line is dropped and does not expand the group
        assert_eq!("[a, b]", print("b"));
        // Does not fit: the blank line is kept and carries no indention
        let long = "b".repeat(100);
        assert_eq!(format!("[\n  a,\n\n  {long}\n]"), print(&long));
    }

    #[test]
    fn it_prints_a_group_on_a_single_line_if_it_fits() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &FormatArrayElements {
                items: vec![&token("\"a\""), &token("\"b\""), &token("\"c\""), &token("\"d\"")],
            },
        );

        assert_eq!(r#"["a", "b", "c", "d"]"#, result.as_code());
    }

    #[test]
    fn it_tracks_the_indent_for_each_token() {
        let allocator = Allocator::default();
        let formatted = format_simple(
            &allocator,
            &format_args!(
                token("a"),
                soft_block_indent(&format_args!(
                    token("b"),
                    soft_block_indent(&format_args!(
                        token("c"),
                        soft_block_indent(
                            &format_args!(token("d"), soft_line_break(), token("d"),)
                        ),
                        token("c"),
                    )),
                    token("b"),
                )),
                token("a")
            ),
        );

        assert_eq!(
            r"a
  b
    c
      d
      d
    c
  b
a",
            formatted.as_code()
        );
    }

    // The expected outputs of the `literal_line_break` / `mark_as_root` tests below are
    // verified against Prettier's doc printer (`printDocToString`) with the equivalent
    // `literallineWithoutBreakParent` / `markAsRoot` / `dedentToRoot` documents.

    #[test]
    fn host_part_resolves_against_its_frame_roots() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(
                token("x"),
                host_frame(&align(
                    4,
                    &embedded_root(&format_args!(
                        hard_line_break(),
                        token("c"),
                        host_part(&format_args!(
                            text("a\nb"),
                            dedent_to_root(&format_args!(hard_line_break(), token("r")))
                        )),
                        hard_line_break(),
                        text("d\ne")
                    ))
                ))
            ),
        );

        // The part's `Text` newline and `dedent_to_root` go to the host's column 0, the child's `Text` to its root
        assert_eq!("x\n    ca\nb\nr\n    d\n    e", result.as_code());
    }

    #[test]
    fn host_part_prints_the_child_prefixes_as_spaces() {
        let allocator = Allocator::default();
        let child = test_format_with(|f| {
            write!(
                f,
                [
                    hard_line_break(),
                    token("> "),
                    prefix_align(
                        &"> ",
                        &format_args!(
                            token("q"),
                            host_part(&indent(&format_args!(hard_line_break(), token("y")))),
                            hard_line_break(),
                            token("z")
                        )
                    )
                ]
            );
        });
        let content = test_format_with(|f| {
            write!(
                f,
                [
                    token("x"),
                    host_frame(&child),
                    hard_line_break(),
                    token("| "),
                    prefix_align(&"| ", &host_frame(&child))
                ]
            );
        });
        let result = format_simple(&allocator, &content);
        // A prefix the child opened prints as spaces in the part, one before the frame stays
        assert_eq!("x\n> q\n    y\n> z\n| \n| > q\n|     y\n| > z", result.as_code());

        let options =
            PrinterOptions { indent_style: IndentStyle::Tab, ..PrinterOptions::default() };
        let result = format_simple_with_options(&allocator, &content, options);
        // Spaces stay spaces under tabs
        assert_eq!("x\n> q\n  \ty\n> z\n| \n| > q\n|   \ty\n| > z", result.as_code());
    }

    #[test]
    fn host_part_finds_the_frame_of_its_depth() {
        let allocator = Allocator::default();
        let tag = |tag: Tag| FormatElement::Tag(tag);
        let content = test_format_with(|f| {
            f.write_element(tag(Tag::StartHostFrame(0)));
            write!(
                f,
                align(
                    2,
                    &embedded_root(&test_format_with(|f| {
                        f.write_element(tag(Tag::StartHostFrame(1)));
                        write!(
                            f,
                            align(
                                2,
                                &embedded_root(&test_format_with(|f| {
                                    write!(f, [hard_line_break(), token("c")]);
                                    for depth in [0, 1, 2] {
                                        f.write_element(tag(Tag::StartHostPart(depth)));
                                        write!(f, text("a\nb"));
                                        f.write_element(tag(Tag::EndHostPart));
                                    }
                                }))
                            )
                        );
                        f.write_element(tag(Tag::EndHostFrame));
                    }))
                )
            );
            f.write_element(tag(Tag::EndHostFrame));
        });
        let result = format_simple(&allocator, &content);

        // Depth 0 skips the inner frame (column 0), depth 1 finds it (the outer `embedded_root`, column 2),
        // depth 2 has none and resolves where it is (the inner `embedded_root`, column 4)
        assert_eq!("    ca\nba\n  ba\n    b", result.as_code());
    }

    #[test]
    fn host_part_ending_a_line_leaves_the_child_indention_pending() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(
                token("x"),
                host_frame(&format_args!(
                    hard_line_break(),
                    token("> "),
                    prefix_align(
                        &"> ",
                        &format_args!(
                            token("q"),
                            host_part(&format_args!(
                                hard_line_break(),
                                token("y"),
                                hard_line_break()
                            )),
                            token("z")
                        )
                    )
                ))
            ),
        );

        assert_eq!("x\n> q\n  y\n> z", result.as_code());
    }

    #[test]
    fn host_part_finds_a_frame_opened_inside_a_part() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &host_frame(&align(
                2,
                &embedded_root(&format_args!(
                    token("c"),
                    // The host opens a root of its own in a part, and a frame of the same depth in it
                    host_part(&align(
                        4,
                        &embedded_root(&host_frame(&align(
                            2,
                            &embedded_root(&format_args!(
                                hard_line_break(),
                                token("x"),
                                host_part(&text("a\nb"))
                            ))
                        )))
                    )),
                    hard_line_break(),
                    host_part(&text("c\nd"))
                )),
            )),
        );

        // The inner part resolves against the inner frame (the host's root at column 6), the later one the outer (column 0)
        assert_eq!("c\n        xa\n      b\n  c\nd", result.as_code());
    }

    #[test]
    fn host_part_spaces_a_wide_prefix_and_rebuilds_the_spaces_after_it() {
        let allocator = Allocator::default();
        let wide = "=================================> ";
        let result = format_simple(
            &allocator,
            &host_frame(&format_args!(
                token("p"),
                prefix_align(
                    &"=================================> ",
                    &space_align(
                        2,
                        &host_part(&format_args!(
                            hard_line_break(),
                            token("y"),
                            empty_line(),
                            token("z")
                        ))
                    )
                )
            )),
        );

        // 35 spaces for the prefix (two space chunks), 2 for the spaces prefix after it, and no whitespace on the blank line
        let pad = " ".repeat(wide.len() + 2);
        assert_eq!(std::format!("p\n{pad}y\n\n{pad}z"), result.as_code());
    }

    #[test]
    fn host_part_in_a_line_suffix_after_its_frame_resolves_in_place() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(
                host_frame(&format_args!(token("a"), line_suffix(&host_part(&token(" // b"))))),
                align(2, &embedded_root(&format_args!(hard_line_break(), token("c")))),
                hard_line_break(),
                token("d")
            ),
        );

        // The suffix prints at the next line break, after the frame closed: the part has no frame and resolves in place
        assert_eq!("a // b\n  c\nd", result.as_code());
    }

    #[test]
    fn empty_host_part_leaves_the_pending_indention() {
        let allocator = Allocator::default();
        let empty = test_format_with(|_| {});
        let result = format_simple(
            &allocator,
            &align(
                2,
                &mark_as_root(&format_args!(
                    token("a"),
                    align(4, &format_args!(literal_line_break(), host_part(&empty), token("b")))
                )),
            ),
        );

        // The literal line's root (column 2) stays pending: the part broke no line
        assert_eq!("a\n  b", result.as_code());
    }

    #[test]
    fn literal_line_break_prints_at_column_zero_without_trimming() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(
                token("a"),
                indent(&format_args!(
                    hard_line_break(),
                    token("b "),
                    literal_line_break(),
                    token("c")
                )),
                hard_line_break(),
                token("d")
            ),
        );

        // The trailing space after `b` is preserved and `c` starts at column 0.
        assert_eq!("a\n  b \nc\nd", result.as_code());
    }

    #[test]
    fn literal_line_break_always_prints_the_newline() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(token("a"), literal_line_break(), literal_line_break(), token("b")),
        );

        // Unlike `hard_line_break`, consecutive literal lines are not collapsed.
        assert_eq!("a\n\nb", result.as_code());
    }

    #[test]
    fn literal_line_break_returns_to_marked_root() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(
                token("k:"),
                align(
                    2,
                    &format_args!(
                        hard_line_break(),
                        token("line1"),
                        mark_as_root(&literal_line_break()),
                        token("line2")
                    )
                ),
                hard_line_break(),
                token("z")
            ),
        );

        // Without `mark_as_root`, `line2` would start at column 0.
        assert_eq!("k:\n  line1\n  line2\nz", result.as_code());
    }

    #[test]
    fn literal_line_break_expands_the_enclosing_group() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &group(&format_args!(
                token("<"),
                soft_line_break(),
                token("a"),
                literal_line_break(),
                token("b"),
                soft_line_break(),
                token(">")
            )),
        );

        assert_eq!("<\na\nb\n>", result.as_code());
    }

    #[test]
    fn literal_line_break_flushes_line_suffixes() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(
                token("a"),
                line_suffix(&token(" // c")),
                literal_line_break(),
                token("b")
            ),
        );

        assert_eq!("a // c\nb", result.as_code());
    }

    #[test]
    fn line_suffix_modes() {
        fn print(
            first: &'static str,
            between: &'static str,
            (apart, in_place): (bool, bool),
        ) -> String {
            let allocator = Allocator::default();
            let second = test_format_with(|f| {
                let comment = test_format_with(|f| write!(f, [space(), token("/* 2 */")]));
                let mut second = line_suffix(&comment);
                if apart {
                    second = second.apart();
                }
                if in_place {
                    second = second.in_place();
                }
                write!(f, second);
            });
            let result = format_simple(
                &allocator,
                &format_args!(
                    token("a"),
                    line_suffix(&format_args!(space(), token(first))),
                    group(&format_args!(soft_line_break(), token(between))),
                    second,
                    token(";"),
                    hard_line_break(),
                    token("b")
                ),
            );
            result.as_code().to_string()
        }

        assert_eq!("ab; // 1 /* 2 */\nb", print("// 1", "b", (false, false)));
        assert_eq!("ab; // 1\n/* 2 */\nb", print("// 1", "b", (true, false)));
        assert_eq!("ab; // 1\n/* 2 */\nb", print("// 1", "b", (true, true)));

        // Where the soft line breaks, the first one does not wait any more
        let long = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\
            bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        assert_eq!(format!("a // 1\n{long} /* 2 */;\nb"), print("// 1", long, (true, true)));
        assert_eq!(format!("a // 1\n{long}; /* 2 */\nb"), print("// 1", long, (true, false)));
    }

    #[test]
    fn line_suffix_boundary_breaks_enclosing_group() {
        fn print(has_comment: bool) -> String {
            let allocator = Allocator::default();
            let comment = token(" // c");
            let result = format_simple(
                &allocator,
                &group(&format_args!(
                    token("["),
                    soft_block_indent(&format_args!(
                        token("1,"),
                        has_comment.then(|| line_suffix(&comment)),
                        soft_line_break_or_space(),
                        line_suffix_boundary(),
                        token("2")
                    )),
                    token("]")
                )),
            );
            result.as_code().to_string()
        }

        assert_eq!("[1, 2]", print(false));
        assert_eq!("[\n  1, // c\n  2\n]", print(true));
    }

    #[test]
    fn line_suffix_boundary_after_group() {
        fn print(boundary: LineSuffixBoundary) -> String {
            let allocator = Allocator::default();
            let result = format_simple(
                &allocator,
                &format_args!(
                    group(&format_args!(token("a"), soft_line_break_or_space(), token("b"))),
                    line_suffix(&token(" // c")),
                    boundary,
                    token("d")
                ),
            );
            result.as_code().to_string()
        }

        assert_eq!("a\nb // c\nd", print(line_suffix_boundary()));
        assert_eq!("a b // c\nd", print(line_suffix_boundary().ends_line()));
    }

    #[test]
    fn group_inside_line_suffix() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(
                token("a"),
                line_suffix(&group(&format_args!(
                    token(" b"),
                    soft_line_break_or_space(),
                    token("c")
                ))),
                hard_line_break(),
                token("d")
            ),
        );

        assert_eq!("a b c\nd", result.as_code());
    }

    #[test]
    fn dedent_to_root_returns_to_marked_root() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(
                token("k:"),
                align(
                    2,
                    &mark_as_root(&format_args!(
                        hard_line_break(),
                        token("a"),
                        indent(&format_args!(
                            hard_line_break(),
                            token("deep"),
                            dedent_to_root(&format_args!(hard_line_break(), token("back")))
                        ))
                    ))
                )
            ),
        );

        // `dedent_to_root` returns to the `mark_as_root` indention (column 2), not column 0.
        assert_eq!("k:\n  a\n    deep\n  back", result.as_code());
    }

    #[test]
    fn a_group_after_a_flat_multiline_text_is_measured_again() {
        let allocator = Allocator::default();
        let long = "b".repeat(100);
        let result = format_simple(
            &allocator,
            &group(&format_args!(
                token("["),
                text("x\ny").without_expand_parent(),
                token(", "),
                group(&format_args!(token("["), soft_block_indent(&text(&long)), token("]"))),
                token("]")
            )),
        );

        // The outer group fits up to the newline, the inner one does not after it
        assert_eq!(format!("[x\ny, [\n  {long}\n]]"), result.as_code());
    }

    #[test]
    fn a_group_after_a_flat_multiline_text_entry_is_measured_again() {
        // Same as above, with the text alone in an entry (`print_entry` prints it without the walk)
        let allocator = Allocator::default();
        let long = "b".repeat(100);
        let content = test_format_with(|f| {
            write!(
                f,
                [group(&format_args!(
                    token("["),
                    best_fitting![text("x\ny").without_expand_parent(), token("never chosen")],
                    token(", "),
                    group(&format_args!(token("["), soft_block_indent(&text(&long)), token("]"))),
                    token("]")
                ))]
            );
        });
        let result = format_simple(&allocator, &content);

        assert_eq!(format!("[x\ny, [\n  {long}\n]]"), result.as_code());
    }

    #[test]
    fn embedded_root_resumes_text_newlines() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(
                text("p\nq"),
                align(
                    2,
                    &embedded_root(&format_args!(
                        hard_line_break(),
                        group(&format_args!(
                            token("["),
                            soft_line_break(),
                            text("x\ny").without_expand_parent(),
                            token(", 1]")
                        )),
                        align(
                            2,
                            &mark_as_root(&format_args!(
                                hard_line_break(),
                                text("a\nb"),
                                literal_line_break(),
                                token("c")
                            ))
                        )
                    ))
                )
            ),
        );

        // - Outside, a `Text` newline goes to column 0
        // - Inside, to the embedding's column 2, and a non-expanding `Text` keeps its group flat
        // - A root the child opens moves only the literal line (column 4)
        assert_eq!("p\nq\n  [x\n  y, 1]\n    a\n  b\n    c", result.as_code());
    }

    #[test]
    fn literal_blank_lines_have_no_trailing_whitespace() {
        let allocator = Allocator::default();
        let literal_lines = test_format_with(|f| {
            write!(
                f,
                [
                    hard_line_break(),
                    token("a"),
                    literal_line_break(),
                    literal_line_break(),
                    literal_line_break(),
                    token("b")
                ]
            );
        });
        let result = format_simple(
            &allocator,
            &format_args!(
                token("-"),
                align(2, &embedded_root(&format_args!(hard_line_break(), text("a\n\n\nb")))),
                hard_line_break(),
                prefix_align(
                    &"> ",
                    &embedded_root(&format_args!(hard_line_break(), text("a\n\n\nb")))
                ),
                hard_line_break(),
                token("-"),
                align(2, &mark_as_root(&literal_lines)),
                hard_line_break(),
                prefix_align(&"> ", &mark_as_root(&literal_lines))
            ),
        );

        // A blank line takes no indention and a trimmed prefix, in a `Text` as between literal lines
        assert_eq!(
            "-\n  a\n\n\n  b\n> a\n>\n>\n> b\n-\n  a\n\n\n  b\n> a\n>\n>\n> b",
            result.as_code()
        );
    }

    /// Composes the document shape of Prettier's YAML block scalar printing
    /// (`language-yaml/print/block.js`): content indented via `align`,
    /// non-blank line boundaries as `mark_as_root(&literal_line_break())`,
    /// so continuation lines keep the block's base indention,
    /// blank runs as `exact_line_breaks` (no indention on the blank line),
    /// and the keep-chomping (`|+`) trailing newline as raw verbatim text.
    #[test]
    fn yaml_block_scalar_shaped_document() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(
                token("k: |+"),
                align(
                    2,
                    &format_args!(
                        hard_line_break(),
                        token("hello world"),
                        exact_line_breaks(2),
                        token("next"),
                        dedent_to_root(&text("\n"))
                    )
                )
            ),
        );

        assert_eq!("k: |+\n  hello world\n\n  next\n", result.as_code());
    }

    /// `align(0)` pushes no frame: the content prints at the current indention,
    /// and in tab mode the next `indent` does not gain a tab for it.
    #[test]
    fn zero_width_align_is_identity() {
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            write!(
                f,
                [
                    token("a"),
                    align(
                        0,
                        &format_args!(
                            hard_line_break(),
                            token("b"),
                            indent(&format_args!(hard_line_break(), token("c")))
                        )
                    )
                ]
            );
        });

        let result = format_simple(&allocator, &content);
        assert_eq!("a\nb\n  c", result.as_code());

        let options =
            PrinterOptions { indent_style: IndentStyle::Tab, ..PrinterOptions::default() };
        let result = format_simple_with_options(&allocator, &content, options);
        assert_eq!("a\nb\n\tc", result.as_code());
    }

    /// Known divergence from Prettier: a hard line directly after a column-0 literal line
    /// is absorbed by the "only print a newline if the line isn't already empty" rule
    /// (Prettier prints both newlines). When a consumer needs the extra structural newline
    /// after a trailing literal line (e.g. after a keep-chomping YAML block scalar),
    /// use `empty_line()` which prints exactly one newline in this state.
    #[test]
    fn hard_line_after_column_zero_literal_line_is_absorbed() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(token("a"), literal_line_break(), hard_line_break(), token("b")),
        );
        assert_eq!("a\nb", result.as_code());

        let result = format_simple(
            &allocator,
            &format_args!(token("a"), literal_line_break(), empty_line(), token("b")),
        );
        assert_eq!("a\n\nb", result.as_code());
    }

    #[test]
    fn it_converts_line_endings() {
        let allocator = Allocator::default();
        let options = PrinterOptions {
            indent_style: IndentStyle::Tab,
            line_ending: LineEnding::Crlf,
            ..PrinterOptions::default()
        };

        let result = format_simple_with_options(
            &allocator,
            &format_args!(
                token("function main() {"),
                block_indent(&text("let x = `This is a multiline\nstring`;")),
                token("}"),
                hard_line_break()
            ),
            options,
        );

        assert_eq!(
            "function main() {\r\n\tlet x = `This is a multiline\r\nstring`;\r\n}\r\n",
            result.as_code()
        );
    }

    #[test]
    fn it_converts_line_endings_to_cr() {
        let allocator = Allocator::default();
        let options = PrinterOptions {
            indent_style: IndentStyle::Tab,
            line_ending: LineEnding::Cr,
            ..PrinterOptions::default()
        };

        let result = format_simple_with_options(
            &allocator,
            &format_args!(
                token("function main() {"),
                block_indent(&text("let x = `This is a multiline\nstring`;")),
                token("}"),
                hard_line_break()
            ),
            options,
        );

        assert_eq!(
            "function main() {\r\tlet x = `This is a multiline\rstring`;\r}\r",
            result.as_code()
        );
    }

    #[test]
    fn it_breaks_a_group_if_a_string_contains_a_newline() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &FormatArrayElements {
                items: vec![&text("`This is a string spanning\ntwo lines`"), &token("\"b\"")],
            },
        );

        assert_eq!(
            r#"[
  `This is a string spanning
two lines`,
  "b",
]"#,
            result.as_code()
        );
    }

    #[test]
    fn it_breaks_a_group_if_it_contains_a_hard_line_break() {
        let allocator = Allocator::default();
        let result =
            format_simple(&allocator, &group(&format_args!(token("a"), block_indent(&token("b")))));

        assert_eq!("a\n  b\n", result.as_code());
    }

    #[test]
    fn it_breaks_parent_groups_if_they_dont_fit_on_a_single_line() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &FormatArrayElements {
                items: vec![
                    &token("\"a\""),
                    &token("\"b\""),
                    &token("\"c\""),
                    &token("\"d\""),
                    &FormatArrayElements {
                        items: vec![
                            &token("\"0123456789\""),
                            &token("\"0123456789\""),
                            &token("\"0123456789\""),
                            &token("\"0123456789\""),
                            &token("\"0123456789\""),
                            &token("\"0123456789\""),
                        ],
                    },
                ],
            },
        );

        assert_eq!(
            r#"[
  "a",
  "b",
  "c",
  "d",
  ["0123456789", "0123456789", "0123456789", "0123456789", "0123456789", "0123456789"],
]"#,
            result.as_code()
        );
    }

    #[test]
    fn it_use_the_indent_character_specified_in_the_options() {
        let allocator = Allocator::default();
        let options = PrinterOptions {
            indent_style: IndentStyle::Tab,
            indent_width: 2.try_into().unwrap(),
            print_width: PrintWidth::new(19),
            ..PrinterOptions::default()
        };

        let result = format_simple_with_options(
            &allocator,
            &FormatArrayElements {
                items: vec![&token("'a'"), &token("'b'"), &token("'c'"), &token("'d'")],
            },
            options,
        );

        assert_eq!("[\n\t'a',\n\t\'b',\n\t\'c',\n\t'd',\n]", result.as_code());
    }

    #[test]
    fn it_prints_consecutive_hard_lines_as_one() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(
                token("a"),
                hard_line_break(),
                hard_line_break(),
                hard_line_break(),
                token("b"),
            ),
        );

        assert_eq!("a\nb", result.as_code());
    }

    #[test]
    fn it_prints_consecutive_empty_lines_as_one() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(token("a"), empty_line(), empty_line(), empty_line(), token("b"),),
        );

        assert_eq!("a\n\nb", result.as_code());
    }

    #[test]
    fn it_prints_consecutive_mixed_lines_as_one() {
        let allocator = Allocator::default();
        let result = format_simple(
            &allocator,
            &format_args!(
                token("a"),
                empty_line(),
                hard_line_break(),
                empty_line(),
                hard_line_break(),
                token("b"),
            ),
        );

        assert_eq!("a\n\nb", result.as_code());
    }

    #[test]
    fn fill_of_single_token_entries_breaks_at_the_print_width() {
        // Every item and separator is a single-element entry, measured without the walk:
        // `aaaa bbbbb` fills the width exactly, `cc dddddddd` is one over it with the separator's space
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            f.fill()
                .entry(&soft_line_break_or_space(), &token("aaaa"))
                .entry(&soft_line_break_or_space(), &token("bbbbb"))
                .entry(&soft_line_break_or_space(), &token("cc"))
                .entry(&soft_line_break_or_space(), &token("dddddddd"))
                .finish();
        });
        let result = format_simple_with_options(
            &allocator,
            &content,
            PrinterOptions::default().with_print_width(PrintWidth::new(10)),
        );

        assert_eq!("aaaa bbbbb\ncc\ndddddddd", result.as_code());
    }

    fn print_wrapped_class(classes: &str, tail: &str, print_width: u32, group: bool) -> String {
        let class = test_format_with(|f| {
            f.write_element(FormatElement::wrapped_tailwind_class(0));
        });
        let content = test_format_with(|f| {
            write!(f, [token("x=\""), indent(&class), text(tail)]);
        });
        let allocator = Allocator::default();
        let context = SimpleFormatContext::default();
        let mut state = FormatState::new(context, &allocator);
        let mut formatter = crate::Formatter::new(&mut state);
        if group {
            write!(formatter, [crate::builders::group(&content)]);
        } else {
            write!(formatter, [content]);
        }
        let document = Document::new(formatter.into_vec(), vec![classes.to_string()]);
        let classes = [classes.to_string()];
        let options = PrinterOptions::default().with_print_width(PrintWidth::new(print_width));
        let printed = Printer::new(options.clone(), &classes).print(document.elements()).unwrap();
        // As every printer test: the same printed with no flat summaries
        let walked =
            without_summaries(|| Printer::new(options, &classes).print(document.elements()))
                .unwrap();
        assert_eq!(
            printed.as_code(),
            walked.as_code(),
            "printed differently by the flat summaries"
        );
        printed.into_code()
    }

    #[test]
    fn wrapped_class_list_fills_continuation_lines() {
        // Expanded: as many classes per line as fit, continuation lines at the current indention
        assert_eq!(print_wrapped_class("aa bb cc dd ee", "", 10, false), "x=\"aa bb\n  cc dd ee");
    }

    #[test]
    fn wrapped_class_list_counts_its_tail_on_the_last_line() {
        // `  cc dd ee` fills the width exactly, so the closing `"` moves `ee` to a line of its own
        assert_eq!(
            print_wrapped_class("aa bb cc dd ee", "\"", 10, false),
            "x=\"aa bb\n  cc dd\n  ee\""
        );
    }

    #[test]
    fn wrapped_class_list_counts_what_follows_its_string_on_the_last_line() {
        // `  dd ee ff"` would fill the width exactly, but the `,` after the string makes it one over
        assert_eq!(
            print_wrapped_class("aa bb cc dd ee ff", "\"", 11, false),
            "x=\"aa bb cc\n  dd ee ff\""
        );
        assert_eq!(
            print_wrapped_class("aa bb cc dd ee ff", "\",", 11, false),
            "x=\"aa bb cc\n  dd ee\n  ff\","
        );
    }

    #[test]
    fn wrapped_class_list_stays_on_one_line_in_a_flat_group() {
        assert_eq!(print_wrapped_class("aa bb", "\"", 10, true), "x=\"aa bb\"");
        // A group that doesn't fit breaks the classes, like an expanded `fill`
        assert_eq!(print_wrapped_class("aa bb cc", "\"", 10, true), "x=\"aa bb\n  cc\"");
    }

    #[test]
    fn test_fill_breaks() {
        let allocator = Allocator::default();
        let context = SimpleFormatContext::default();
        let mut state = FormatState::new(context, &allocator);
        let mut formatter = crate::Formatter::new(&mut state);

        formatter
            .fill()
            // These all fit on the same line together
            .entry(&soft_line_break_or_space(), &format_args!(token("1"), token(",")))
            .entry(&soft_line_break_or_space(), &format_args!(token("2"), token(",")))
            .entry(&soft_line_break_or_space(), &format_args!(token("3"), token(",")))
            // This one fits on a line by itself,
            .entry(&soft_line_break_or_space(), &format_args!(token("723493294"), token(",")))
            // fits without breaking
            .entry(
                &soft_line_break_or_space(),
                &group(&format_args!(token("["), soft_block_indent(&token("5")), token("],"))),
            )
            // this one must be printed in expanded mode to fit
            .entry(
                &soft_line_break_or_space(),
                &group(&format_args!(
                    token("["),
                    soft_block_indent(&token("123456789")),
                    token("]"),
                )),
            )
            .finish();

        let document = Document::new(formatter.into_vec(), Vec::default());

        let printed = Printer::new(
            PrinterOptions::default()
                .with_indent_style(IndentStyle::Tab)
                .with_print_width(PrintWidth::new(10)),
            &[],
        )
        .print(document.elements())
        .unwrap();

        assert_eq!(printed.as_code(), "1, 2, 3,\n723493294,\n[5],\n[\n\t123456789\n]");
    }

    #[test]
    fn line_suffix_printed_at_end() {
        let allocator = Allocator::default();
        let printed = format_simple(
            &allocator,
            &format_args!(
                group(&format_args!(
                    token("["),
                    soft_block_indent(&test_format_with(|f| {
                        f.fill()
                            .entry(
                                &soft_line_break_or_space(),
                                &format_args!(token("1"), token(",")),
                            )
                            .entry(
                                &soft_line_break_or_space(),
                                &format_args!(token("2"), token(",")),
                            )
                            .entry(
                                &soft_line_break_or_space(),
                                &format_args!(token("3"), if_group_breaks(&token(","))),
                            )
                            .finish();
                    })),
                    token("]")
                )),
                token(";"),
                &line_suffix(&format_args!(space(), token("// trailing"), space()))
            ),
        );

        assert_eq!(printed.as_code(), "[1, 2, 3]; // trailing");
    }

    #[test]
    fn conditional_with_group_id_in_fits() {
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            let group_id = f.state().group_id("test");
            write!(
                f,
                [
                    group(&format_args!(
                        token("The referenced group breaks."),
                        hard_line_break()
                    ))
                    .with_group_id(Some(group_id)),
                    group(&format_args!(
                        token("This group breaks because:"),
                        soft_line_break_or_space(),
                        if_group_fits_on_line(&token("This content fits but should not be printed.")).with_group_id(Some(group_id)),
                        if_group_breaks(&token("It measures with the 'if_group_breaks' variant because the referenced group breaks and that's just way too much text.")).with_group_id(Some(group_id)),
                    ))
                ]
            );
        });

        let printed = format_simple(&allocator, &content);

        assert_eq!(
            printed.as_code(),
            "The referenced group breaks.\nThis group breaks because:\nIt measures with the 'if_group_breaks' variant because the referenced group breaks and that's just way too much text."
        );
    }

    #[test]
    fn conditional_content_is_transparent_to_expand_propagation() {
        // A hard line inside a conditional body expands the enclosing group
        // even when the body never prints (see the `if_group_breaks` docs): conditional tags are not expansion boundaries.
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            let group_id = f.state().group_id("watched");
            write!(f, [group(&token("short")).with_group_id(Some(group_id)), space()]);
            write!(
                f,
                [group(&format_args!(
                    token("a"),
                    soft_line_break_or_space(),
                    if_group_breaks(&hard_line_break()).with_group_id(Some(group_id)),
                    token("b"),
                ))]
            );
        });

        let printed = format_simple(&allocator, &content);

        // The watched group is flat, so the conditional body is skipped — yet its hard
        // line already expanded the enclosing group: `a b` would fit, but prints broken.
        assert_eq!(printed.as_code(), "short a\nb");
    }

    #[test]
    fn hard_line_without_expand_parent_breaks_but_does_not_propagate() {
        // Prettier's `hardlineWithoutBreakParent`: always prints a line break,
        // yet the enclosing group still measures flat and its soft lines stay flat.
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            write!(
                f,
                [group(&format_args!(
                    token("a"),
                    soft_line_break_or_space(),
                    token("b"),
                    hard_line_break().without_expand_parent(),
                    token("c"),
                ))]
            );
        });

        let printed = format_simple(&allocator, &content);

        assert_eq!(printed.as_code(), "a b\nc");
    }

    #[test]
    fn best_fitting_is_an_expansion_boundary() {
        // A hard line inside a `best_fitting` variant does not expand enclosing groups
        // (see `format_element/flat.rs`): the group around it still measures flat
        // and the most-flat variant is chosen.
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            write!(
                f,
                [group(&format_args!(
                    token("a"),
                    soft_line_break_or_space(),
                    best_fitting![
                        format_args!(token("first")),
                        format_args!(token("expanded"), hard_line_break(), token("tail")),
                    ],
                ))]
            );
        });

        let printed = format_simple(&allocator, &content);

        assert_eq!(printed.as_code(), "a first");
    }

    #[test]
    fn best_fitting_selects_a_variant_whose_content_force_breaks() {
        // Variant measurement early-exits `Yes` at the first line break: a variant
        // holding a forced break is still selected when its first line fits, so
        // "does this content break" cannot drive variant selection
        // (watch a group id with `if_group_breaks` for that).
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            write!(
                f,
                [best_fitting![
                    format_args!(
                        token("first line"),
                        group(&format_args!(token(" broken"), hard_line_break(), token("tail")))
                    ),
                    format_args!(token("never chosen")),
                ]]
            );
        });

        let printed = format_simple(&allocator, &content);

        assert_eq!(printed.as_code(), "first line broken\ntail");
    }

    /// A conditional content that precedes its group only prints because the measurement of
    /// the enclosing group walked into that group and noted its mode.
    /// Skipping a group by its flat summary must leave the same notes.
    #[test]
    fn forward_group_reference_reads_the_mode_noted_by_a_measurement() {
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            let id = f.state().group_id("later");
            write!(
                f,
                [group(&format_args!(
                    if_group_breaks(&token("breaks ")).with_group_id(Some(id)),
                    if_group_fits_on_line(&token("fits ")).with_group_id(Some(id)),
                    // Skipped as a whole: the group with the id is nested in it
                    group(&format_args!(
                        token("a"),
                        group(&token("b")).with_group_id(Some(id)),
                        token("c")
                    )),
                    soft_line_break_or_space(),
                    token(
                        "this text does not fit on the rest of the line, so the outer group breaks, .........."
                    )
                ))]
            );
        });
        let printed = format_simple(&allocator, &content);

        assert_eq!(
            printed.as_code(),
            "fits abc this text does not fit on the rest of the line, so the outer group breaks, .........."
        );
    }

    /// A conditional content left out when flat that ends in an interned slice:
    /// the group around it has no flat summary, whose skip of that content scans one slice
    /// (it would miss the group `g` after it, and the condition on `g` after the group).
    /// The same nested in a conditional content left out when flat, which drops what it holds.
    #[test]
    fn conditional_content_ending_in_interned_content_has_no_flat_summary() {
        let print = |nested: bool| {
            let allocator = Allocator::default();
            let content = test_format_with(|f| {
                let id = f.state().group_id("g");
                let expanded = || {
                    FormatElement::Tag(Tag::StartConditionalContent(Condition::new(
                        PrintMode::Expanded,
                    )))
                };
                let end = || FormatElement::Tag(Tag::EndConditionalContent);
                let tail = Interned::new(ArenaVec::from_iter_in(
                    [FormatElement::token("X"), end()],
                    &f.allocator(),
                ));
                f.write_element(FormatElement::Tag(Tag::StartGroup(Group::new())));
                f.write_element(FormatElement::token("a"));
                if nested {
                    f.write_element(expanded());
                }
                f.write_element(expanded());
                f.write_element(FormatElement::Interned(tail));
                if nested {
                    f.write_element(FormatElement::token("Y"));
                    f.write_element(end());
                }
                write!(f, [group(&token("b")).with_group_id(Some(id))]);
                f.write_element(FormatElement::Tag(Tag::EndGroup));
                write!(f, [if_group_fits_on_line(&token("12345678")).with_group_id(Some(id))]);
            });
            format_simple_with_options(&allocator, &content, narrow_options()).into_code()
        };

        assert_eq!(print(false), "aXb");
        assert_eq!(print(true), "aXYb");
    }

    /// A printed group cloned into rewritten IR (as `map_text_in_ir` does) leaves the printer's notes behind:
    /// they describe the content it was printed with.
    #[test]
    fn cloned_group_is_analyzed_again() {
        let allocator = Allocator::default();
        let mut state = FormatState::new(SimpleFormatContext::default(), &allocator);
        let mut buffer = crate::Formatter::new(&mut state);
        write!(buffer, [group(&format_args!(token("a"), soft_line_break_or_space(), token("b")))]);
        let elements = buffer.into_vec();
        let options = narrow_options();
        let printed = Printer::with_capacity(0, options.clone(), &[]).print(&elements).unwrap();
        assert_eq!(printed.as_code(), "a b");

        let rewritten = ArenaVec::from_iter_in(
            elements.iter().enumerate().map(|(index, element)| {
                if index == 1 { FormatElement::token("12345678") } else { element.clone() }
            }),
            &&allocator,
        );
        let printed = Printer::with_capacity(0, options, &[]).print(&rewritten).unwrap();

        assert_eq!(printed.as_code(), "12345678\nb");
    }

    /// A flat group with a summary prints in one loop (`Printer::print_flat`):
    /// the content left out when flat stays out, and the content printed when flat is printed.
    #[test]
    fn flat_group_prints_only_the_flat_conditional_content() {
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            write!(
                f,
                [group(&format_args!(
                    token("a"),
                    if_group_breaks(&token("X")),
                    if_group_fits_on_line(&token("Y")),
                    soft_line_break_or_space(),
                    token("b")
                ))]
            );
        });

        let printed = format_simple(&allocator, &content);

        assert_eq!(printed.as_code(), "aY b");
    }

    /// A flat group with a summary notes its nested groups with an id as flat,
    /// for the conditional content after it that refers to them.
    #[test]
    fn flat_group_notes_its_nested_group_ids() {
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            let id = f.state().group_id("nested");
            write!(
                f,
                [
                    group(&format_args!(token("a"), group(&token("b")).with_group_id(Some(id)))),
                    if_group_breaks(&token(" breaks")).with_group_id(Some(id)),
                    if_group_fits_on_line(&token(" fits")).with_group_id(Some(id)),
                ]
            );
        });

        let printed = format_simple(&allocator, &content);

        assert_eq!(printed.as_code(), "ab fits");
    }

    /// A `dedent` with no indention to drop still restores the one an enclosing `dedent` dropped (`end_dedent`),
    /// so a group that holds one changes the indention of the lines after it: it has no flat summary
    /// and prints element by element, as before.
    #[test]
    fn flat_group_with_a_nested_dedent_keeps_its_effect_on_the_indention() {
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            write!(
                f,
                [indent(&format_args!(
                    token("a"),
                    hard_line_break(),
                    dedent(&format_args!(
                        group(&format_args!(token("b"), dedent(&dedent(&token("c"))))),
                        hard_line_break(),
                        token("d")
                    ))
                ))]
            );
        });

        let printed = format_simple(&allocator, &content);

        assert_eq!(printed.as_code(), "a\n  bc\n  d");
    }

    /// The same group with an id printed twice, the second time inside an `indent_if_group_breaks` on it:
    /// its end tag undoes what its start tag did, whatever mode its group gets in between.
    /// Expanded, then flat: the indent it pushed is popped, not left for the align's end to pop instead of its own.
    #[test]
    fn indent_if_group_breaks_pops_the_indent_it_pushed() {
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            let id = f.state().group_id("g");
            let reused = f.intern(&group(&token("123456789")).with_group_id(Some(id))).unwrap();
            let reused = test_format_with(|f| f.write_element(reused.clone()));
            write!(
                f,
                [
                    group(&format_args!(
                        token("x"),
                        hard_line_break().without_expand_parent(),
                        reused,
                        group(&align(3, &indent_if_group_breaks(&reused, id))),
                    )),
                    hard_line_break(),
                    token("z")
                ]
            );
        });

        let printed = format_simple_with_options(&allocator, &content, narrow_options());

        assert_eq!(printed.as_code(), "x\n123456789123456789\nz");
    }

    /// Flat, then expanded: it pops nothing, as it pushed nothing (the enclosing indent stays).
    #[test]
    fn indent_if_group_breaks_pops_nothing_when_it_pushed_nothing() {
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            let id = f.state().group_id("g");
            let reused = f.intern(&group(&token("123456")).with_group_id(Some(id))).unwrap();
            let reused = test_format_with(|f| f.write_element(reused.clone()));
            write!(
                f,
                [indent(&format_args!(
                    token("x"),
                    hard_line_break(),
                    reused,
                    hard_line_break(),
                    indent_if_group_breaks(&format_args!(token("abc"), reused), id),
                    hard_line_break(),
                    token("z")
                ))]
            );
        });

        let printed = format_simple_with_options(&allocator, &content, narrow_options());

        assert_eq!(printed.as_code(), "x\n  123456\n  abc123456\n  z");
    }

    /// Unbalanced tags in a group with a flat summary: the normal path returns an error,
    /// and a debug build stops `print_flat`, which would print them.
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "in a group with a flat summary")]
    fn flat_group_with_unbalanced_tags_panics_in_debug_builds() {
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            f.write_element(FormatElement::Tag(Tag::StartGroup(Group::new())));
            f.write_element(FormatElement::Tag(Tag::StartIndent));
            f.write_element(FormatElement::token("x"));
            f.write_element(FormatElement::Tag(Tag::EndAlign));
            f.write_element(FormatElement::Tag(Tag::EndGroup));
        });

        format_simple(&allocator, &content);
    }

    /// A group expanded from outside after the printer analyzed it: a debug build stops it.
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "after the printer analyzed the group")]
    fn expand_after_printing_panics_in_debug_builds() {
        let allocator = Allocator::default();
        let mut state = FormatState::new(SimpleFormatContext::default(), &allocator);
        let mut buffer = crate::Formatter::new(&mut state);
        write!(buffer, [group(&format_args!(token("a"), soft_line_break_or_space(), token("b")))]);
        let elements = buffer.into_vec();
        Printer::with_capacity(0, narrow_options(), &[]).print(&elements).unwrap();

        if let FormatElement::Tag(Tag::StartGroup(group)) = &elements[0] {
            group.expand();
        }
    }

    /// Each tag kind in a group, in a place where an effect that outlives the group shows
    /// (an indent and a level dedent around it, a hard line after it):
    /// a group holding a tag that `Tag::flat` lets into a summary gets one, and prints as it does without,
    /// and a group holding one it keeps out gets none.
    #[test]
    fn every_tag_prints_with_a_flat_summary_as_without_or_keeps_the_group_from_one() {
        struct TestLabel;
        impl crate::format_element::tag::Label for TestLabel {
            fn id(&self) -> u32 {
                1
            }
            fn debug_name(&self) -> &'static str {
                "test"
            }
        }
        static PREFIX: &str = "> ";

        let allocator = Allocator::default();
        let state = FormatState::new(SimpleFormatContext::default(), &allocator);
        let id = state.group_id("g");
        let expanded = || Condition::new(PrintMode::Expanded);
        // A start tag, the content it needs, and its end tag, for every tag kind
        let samples = |kind: TagKind| -> Vec<(Tag, Vec<FormatElement<'static>>, Tag)> {
            let entry = || FormatElement::Tag(Tag::StartEntry);
            let end_entry = || FormatElement::Tag(Tag::EndEntry);
            match kind {
                TagKind::Indent => vec![(Tag::StartIndent, vec![], Tag::EndIndent)],
                TagKind::Align => {
                    vec![(
                        Tag::StartAlign(Align::new(2.try_into().unwrap())),
                        vec![],
                        Tag::EndAlign,
                    )]
                }
                TagKind::Prefix => {
                    vec![(Tag::StartPrefix(Prefix::new(&PREFIX)), vec![], Tag::EndPrefix)]
                }
                // A level dedent nested in another drops nothing, and restores what the outer one dropped
                TagKind::Dedent => vec![
                    (
                        Tag::StartDedent(DedentMode::Level),
                        vec![
                            FormatElement::Tag(Tag::StartDedent(DedentMode::Level)),
                            FormatElement::token("x"),
                            FormatElement::Tag(Tag::EndDedent(DedentMode::Level)),
                        ],
                        Tag::EndDedent(DedentMode::Level),
                    ),
                    (Tag::StartDedent(DedentMode::Root), vec![], Tag::EndDedent(DedentMode::Root)),
                ],
                TagKind::Group => vec![(Tag::StartGroup(Group::new()), vec![], Tag::EndGroup)],
                TagKind::ConditionalContent => vec![
                    (
                        Tag::StartConditionalContent(Condition::new(PrintMode::Flat)),
                        vec![FormatElement::token("x")],
                        Tag::EndConditionalContent,
                    ),
                    (
                        Tag::StartConditionalContent(expanded()),
                        vec![FormatElement::token("x")],
                        Tag::EndConditionalContent,
                    ),
                    (
                        Tag::StartConditionalContent(expanded().with_group_id(Some(id))),
                        vec![FormatElement::token("x")],
                        Tag::EndConditionalContent,
                    ),
                ],
                TagKind::IndentIfGroupBreaks => vec![(
                    Tag::StartIndentIfGroupBreaks(id),
                    vec![],
                    Tag::EndIndentIfGroupBreaks(id),
                )],
                TagKind::Fill => vec![(
                    Tag::StartFill,
                    vec![entry(), FormatElement::token("x"), end_entry()],
                    Tag::EndFill,
                )],
                TagKind::Entry => vec![(Tag::StartEntry, vec![], Tag::EndEntry)],
                TagKind::LineSuffix => {
                    vec![(
                        Tag::StartLineSuffix(LineSuffixMode::default()),
                        vec![FormatElement::token("//")],
                        Tag::EndLineSuffix,
                    )]
                }
                TagKind::Labelled => {
                    vec![(Tag::StartLabelled(LabelId::of(TestLabel)), vec![], Tag::EndLabelled)]
                }
                TagKind::MarkAsRoot => vec![
                    (Tag::StartMarkAsRoot(false), vec![], Tag::EndMarkAsRoot),
                    (Tag::StartMarkAsRoot(true), vec![], Tag::EndMarkAsRoot),
                ],
                TagKind::HostFrame => vec![(Tag::StartHostFrame(0), vec![], Tag::EndHostFrame)],
                TagKind::HostPart => vec![(Tag::StartHostPart(0), vec![], Tag::EndHostPart)],
                // An element, not a tag
                TagKind::TailwindClass => vec![],
            }
        };
        let kinds = [
            TagKind::Indent,
            TagKind::Align,
            TagKind::Prefix,
            TagKind::Dedent,
            TagKind::Group,
            TagKind::ConditionalContent,
            TagKind::IndentIfGroupBreaks,
            TagKind::Fill,
            TagKind::Entry,
            TagKind::LineSuffix,
            TagKind::Labelled,
            TagKind::TailwindClass,
            TagKind::MarkAsRoot,
            TagKind::HostFrame,
            TagKind::HostPart,
        ];
        let tag = FormatElement::Tag;
        for (start, content, end) in kinds.into_iter().flat_map(samples) {
            let summarized = |tag: &Tag| {
                !matches!(
                    tag.flat(),
                    FlatTag::StartOpaque | FlatTag::EndLineSuffix | FlatTag::Unsupported
                )
            };
            let expect_summary = summarized(&start) && summarized(&end);
            let label = format!("{start:?} .. {end:?}");

            let mut elements = vec![
                tag(Tag::StartGroup(Group::new().with_id(Some(id)))),
                FormatElement::token("g"),
                tag(Tag::EndGroup),
                FormatElement::Line(LineMode::Hard),
                tag(Tag::StartIndent),
                FormatElement::token("w"),
                FormatElement::Line(LineMode::Hard),
                tag(Tag::StartDedent(DedentMode::Level)),
            ];
            let index = elements.len();
            elements.extend([
                tag(Tag::StartGroup(Group::new())),
                FormatElement::token("a"),
                tag(start),
                FormatElement::token("b"),
                FormatElement::Line(LineMode::SoftOrSpace),
            ]);
            elements.extend(content);
            elements.extend([
                FormatElement::token("c"),
                tag(end),
                FormatElement::token("d"),
                tag(Tag::EndGroup),
                FormatElement::Line(LineMode::Hard),
                FormatElement::token("z"),
                tag(Tag::EndDedent(DedentMode::Level)),
                tag(Tag::EndIndent),
            ]);
            let elements = ArenaVec::from_iter_in(elements, &&allocator);

            let printed = Printer::with_capacity(0, narrow_options(), &[]).print(&elements);
            let walked = without_summaries(|| {
                Printer::with_capacity(0, narrow_options(), &[]).print(&elements)
            });
            assert_eq!(
                printed.unwrap().as_code(),
                walked.unwrap().as_code(),
                "{label}: printed differently by the flat summary"
            );
            let FormatElement::Tag(Tag::StartGroup(group)) = &elements[index] else {
                unreachable!()
            };
            assert_eq!(group.flat().is_some(), expect_summary, "{label}: the group's summary");
        }
    }

    #[test]
    fn out_of_order_group_ids() {
        let allocator = Allocator::default();
        let content = test_format_with(|f| {
            let id_1 = f.state().group_id("id-1");
            let id_2 = f.state().group_id("id-2");

            write!(
                f,
                [group(&token("Group with id-2")).with_group_id(Some(id_2)), hard_line_break()]
            );

            write!(f,
            [
                group(&token("Group with id-1 does not fit on the line because it exceeds the line width of 100 characters by..........")).with_group_id(Some(id_1)),
                hard_line_break()
            ]);

            write!(
                f,
                [
                    if_group_fits_on_line(&token("Group 2 fits")).with_group_id(Some(id_2)),
                    hard_line_break(),
                    if_group_breaks(&token("Group 1 breaks")).with_group_id(Some(id_1))
                ]
            );
        });

        let printed = format_simple(&allocator, &content);

        assert_eq!(
            printed.as_code(),
            r"Group with id-2
Group with id-1 does not fit on the line because it exceeds the line width of 100 characters by..........
Group 2 fits
Group 1 breaks"
        );
    }

    #[test]
    fn break_group_if_partial_string_exceeds_print_width() {
        let allocator = Allocator::default();
        let options =
            PrinterOptions { print_width: PrintWidth::new(10), ..PrinterOptions::default() };

        let result = format_simple_with_options(
            &allocator,
            &format_args!(group(&format_args!(
                token("("),
                soft_line_break(),
                text("This is a string\n containing a newline"),
                soft_line_break(),
                token(")")
            ))),
            options,
        );

        assert_eq!("(\nThis is a string\n containing a newline\n)", result.as_code());
    }

    struct FormatArrayElements<'a> {
        items: Vec<&'a dyn Format<'a, TestContext<'a>>>,
    }

    impl<'a> Format<'a, TestContext<'a>> for FormatArrayElements<'a> {
        fn fmt(&self, f: &mut crate::Formatter<'_, 'a, TestContext<'a>>) {
            write!(
                f,
                [group(&format_args!(
                    token("["),
                    soft_block_indent(&format_args!(
                        test_format_with(|f| {
                            f.join_with(format_args!(token(","), soft_line_break_or_space()))
                                .entries(&self.items);
                        }),
                        if_group_breaks(&token(",")),
                    )),
                    token("]")
                ))]
            );
        }
    }

    /// Test-only `format_with` closure adapter.
    fn test_format_with<'a, T>(closure: T) -> TestFormatWith<T>
    where
        T: Fn(&mut crate::Formatter<'_, 'a, TestContext<'a>>),
    {
        TestFormatWith { closure }
    }

    struct TestFormatWith<T> {
        closure: T,
    }

    impl<'a, T> Format<'a, TestContext<'a>> for TestFormatWith<T>
    where
        T: Fn(&mut crate::Formatter<'_, 'a, TestContext<'a>>),
    {
        fn fmt(&self, f: &mut crate::Formatter<'_, 'a, TestContext<'a>>) {
            (self.closure)(f);
        }
    }
}
