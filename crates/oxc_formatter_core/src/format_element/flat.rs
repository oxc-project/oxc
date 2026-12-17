//! What the printer notes about a group when it first reaches it, in the group's bits (next to its mode):
//! whether it expands (Prettier's `propagateBreaks`, one group at a time instead of a walk over the whole document),
//! and, when it does not, a "flat summary": what printing it flat does to the line.
//! A fits measurement skips a group with a summary in O(1) instead of walking its elements.
//!
//! A group has a summary only if its effect is the same wherever it is measured:
//! no line that breaks when flat, no multiline text, no line suffix (boundary), no Tailwind class,
//! no conditional content reading another group's mode or ending in another slice than it starts,
//! no host/prefix tags, no first text without width.
//! A tag whose effect outlives the group gives no summary either:
//! using the summary must leave the printer as walking the group would.
//!
//! The printer tests check this: each prints its document with the summaries, then again without them
//! (`without_summaries`), and requires the same output.
//! A change to what gives a summary comes with a printer test of the IR shape it concerns,
//! written by hand when the builders cannot write it (content that crosses an `Interned`).

use crate::GroupId;

use super::{
    FormatElement, LineMode, PrintMode,
    tag::DedentMode,
    tag::{Group, Tag},
};

use super::tag::MODE_MASK;
/// Expansion is propagated into this group and all groups in it.
const COMPUTED: u32 = 1 << 2;
/// The fields below are valid.
const KNOWN: u32 = 1 << 3;
const LEAD_SPACE: u32 = 1 << 4;
const LEAD_LINE: u32 = 1 << 5;
const TRAIL_SPACE: u32 = 1 << 6;
const TRAIL_LINE: u32 = 1 << 7;
const NESTED_IDS: u32 = 1 << 8;
/// (bit 9 is `HAS_TEXT` while summarizing)
const WIDTH_SHIFT: u32 = 10;
const WIDTH_MAX: u32 = 0xFF;
/// Number of elements up to the end tag, plus one. 0: not in one slice, or too long.
const LEN_SHIFT: u32 = 18;
const LEN_MAX: u32 = (1 << 14) - 1;
// The fields do not overlap and fit in the `u32` of a `Group`: mode and flags (bits 0-9), width, length
const _: () = assert!(MODE_MASK < COMPUTED && NESTED_IDS < 1 << 9 && 1 << 9 < 1 << WIDTH_SHIFT);
const _: () = assert!(
    WIDTH_MAX >> 8 == 0 && WIDTH_SHIFT + 8 == LEN_SHIFT && LEN_MAX >> (32 - LEN_SHIFT) == 0
);

// The same flags in a `Flat`
const F_LEAD_SPACE: u64 = LEAD_SPACE as u64;
const F_LEAD_LINE: u64 = LEAD_LINE as u64;
const F_TRAIL_SPACE: u64 = TRAIL_SPACE as u64;
const F_TRAIL_LINE: u64 = TRAIL_LINE as u64;
const F_NESTED_IDS: u64 = NESTED_IDS as u64;

/// What a run of elements does to the line when printed flat, in the bits of a `Group` (the mode bits are 0).
/// `UNKNOWN` takes the place of `COMPUTED` while a run is being summarized,
/// and the width is not capped.
#[derive(Debug, Clone, Copy)]
pub struct Flat(u64);

const UNKNOWN: u64 = 1 << 2;
const HAS_TEXT: u64 = 1 << 9;
const FLAGS: u64 = (1 << WIDTH_SHIFT) - 1;
/// Beyond any line: no summary.
const WIDTH_LIMIT: u64 = 1 << 24;

impl Flat {
    const EMPTY: Self = Self(0);

    #[inline]
    pub fn nested_ids(self) -> bool {
        self.0 & F_NESTED_IDS != 0
    }

    /// A `Space` before the first text: counts if the line is not empty.
    #[inline]
    pub fn lead_space(self) -> bool {
        self.0 & F_LEAD_SPACE != 0
    }

    /// A flat `SoftOrSpace` line before the first text.
    #[inline]
    pub fn lead_line(self) -> bool {
        self.0 & F_LEAD_LINE != 0
    }

    #[inline]
    pub fn trail_space(self) -> bool {
        self.0 & F_TRAIL_SPACE != 0
    }

    #[inline]
    pub fn trail_line(self) -> bool {
        self.0 & F_TRAIL_LINE != 0
    }

    /// From the start of the first text to the end of the last one. 0: no text.
    #[inline]
    #[expect(clippy::cast_possible_truncation, reason = "the width is capped at `WIDTH_LIMIT`")]
    pub fn width(self) -> u32 {
        (self.0 >> WIDTH_SHIFT) as u32
    }

    #[inline]
    fn space(&mut self) {
        self.0 |= if self.0 & HAS_TEXT != 0 { F_TRAIL_SPACE } else { F_LEAD_SPACE };
    }

    #[inline]
    fn line(&mut self) {
        self.0 |= if self.0 & HAS_TEXT != 0 { F_TRAIL_LINE } else { F_LEAD_LINE };
    }

    #[inline]
    fn text(&mut self, width: u32) {
        let bits = self.0;
        let width = u64::from(width);
        if bits & HAS_TEXT != 0 {
            let space = u64::from(bits & (F_TRAIL_SPACE | F_TRAIL_LINE) != 0);
            let mut bits =
                (bits & !(F_TRAIL_SPACE | F_TRAIL_LINE)) + ((space + width) << WIDTH_SHIFT);
            if bits >> WIDTH_SHIFT >= WIDTH_LIMIT {
                bits = (bits & FLAGS) | UNKNOWN | (WIDTH_LIMIT << WIDTH_SHIFT);
            }
            self.0 = bits;
        } else {
            // Whether the line is still empty after a text without width depends on what precedes it
            let unknown = if width == 0 { UNKNOWN } else { 0 };
            self.0 = bits | HAS_TEXT | unknown | (width << WIDTH_SHIFT);
        }
    }

    #[inline]
    fn then(&mut self, next: Self) {
        self.0 |= next.0 & (UNKNOWN | F_NESTED_IDS);
        if next.0 & F_LEAD_SPACE != 0 {
            self.space();
        }
        if next.0 & F_LEAD_LINE != 0 {
            self.line();
        }
        if next.0 & HAS_TEXT != 0 {
            self.text(next.width());
            self.0 |= next.0 & (F_TRAIL_SPACE | F_TRAIL_LINE);
        }
    }

    /// [`Self::then`] for the content of `group`, which notes the group itself if it has an id.
    #[inline]
    fn then_group(&mut self, group: &Group, inner: Self) {
        self.then(inner);
        if group.id().is_some() {
            self.0 |= F_NESTED_IDS;
        }
    }

    /// The bits of a group but its mode.
    #[inline]
    #[expect(clippy::cast_possible_truncation, reason = "the flags are in the low 10 bits")]
    fn pack(self, len: Option<usize>) -> u32 {
        let len = len
            .and_then(|len| u32::try_from(len).ok())
            .filter(|&len| len < LEN_MAX)
            .map_or(0, |len| len + 1);
        let flags = self.0 as u32;
        let mut bits = COMPUTED | (len << LEN_SHIFT) | (flags & NESTED_IDS);
        if self.0 & UNKNOWN == 0 && len != 0 && self.width() <= WIDTH_MAX {
            bits |= KNOWN
                | (flags & (LEAD_SPACE | LEAD_LINE | TRAIL_SPACE | TRAIL_LINE))
                | (self.width() << WIDTH_SHIFT);
        }
        bits
    }

    /// The summary of a computed group.
    #[inline]
    fn unpack(group: &Group) -> Self {
        let bits = group.bits();
        let mut flat =
            u64::from(bits & (LEAD_SPACE | LEAD_LINE | TRAIL_SPACE | TRAIL_LINE | NESTED_IDS));
        let width = u64::from((bits >> WIDTH_SHIFT) & WIDTH_MAX);
        if width > 0 {
            flat |= HAS_TEXT | (width << WIDTH_SHIFT);
        }
        if bits & KNOWN == 0 {
            flat |= UNKNOWN;
        }
        Self(flat)
    }
}

impl Group {
    /// Whether the mode is final: an expanded group stays expanded.
    #[inline]
    pub(crate) fn is_computed(&self) -> bool {
        self.bits() & (COMPUTED | MODE_MASK) != 0
    }

    /// The flat summary and the number of elements up to the end tag.
    #[inline]
    pub(crate) fn flat(&self) -> Option<(Flat, usize)> {
        #[cfg(test)]
        if SUMMARIES_OFF.get() {
            return None;
        }
        let bits = self.bits();
        if bits & KNOWN == 0 {
            return None;
        }
        Some((Flat::unpack(self), len_of(bits)?))
    }

    /// The number of elements up to the end tag, if there is no group with an id in it.
    #[inline]
    pub(crate) fn len_without_nested_ids(&self) -> Option<usize> {
        let bits = self.bits();
        if bits & (COMPUTED | NESTED_IDS) != COMPUTED {
            return None;
        }
        len_of(bits)
    }

    /// The number of elements up to the end tag, if computed and known.
    #[inline]
    fn computed_len(&self) -> Option<usize> {
        let bits = self.bits();
        if bits & COMPUTED == 0 {
            return None;
        }
        len_of(bits)
    }
}

#[cfg(test)]
thread_local! {
    static SUMMARIES_OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` with every flat summary ignored: a group is measured and printed element by element,
/// for tests comparing that with the fast paths.
#[cfg(test)]
pub fn without_summaries<R>(f: impl FnOnce() -> R) -> R {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            SUMMARIES_OFF.set(false);
        }
    }
    SUMMARIES_OFF.set(true);
    let _reset = Reset;
    f()
}

/// The length field of a group's bits: `None` when not known.
#[inline]
fn len_of(bits: u32) -> Option<usize> {
    (bits >> LEN_SHIFT).checked_sub(1).map(|len| len as usize)
}

/// Whether the content of a group of `len` elements, from `start` in `elements`, ends there.
#[inline]
pub fn ends_group_at(elements: &[FormatElement<'_>], start: usize, len: usize) -> bool {
    matches!(elements.get(start + len), Some(FormatElement::Tag(Tag::EndGroup)))
}

#[derive(Debug, Clone, Copy)]
enum FrameKind<'a> {
    Group(&'a Group),
    /// Conditional content printed when flat
    IfFlat,
    /// Conditional content left out when flat
    IfExpanded,
    /// Content whose effect only the printer knows: conditional content with a group id, a line suffix
    Opaque,
    /// A `BestFitting` variant: an expand boundary
    Variant,
}

#[derive(Debug, Clone, Copy)]
struct Frame<'a> {
    kind: FrameKind<'a>,
    /// The enclosing content's summary so far
    saved: Flat,
    /// The slice visit the start tag was seen in
    visit: u32,
    /// Index of the first element of the content in that slice
    start: usize,
}

enum Walk {
    /// The slice ended.
    End(Flat),
    /// The number of open frames is down to what was asked for.
    Closed,
    /// Something expands the open groups, up to the innermost variant.
    Expands,
}

/// Analyzes a group when the printer first reaches it: whether it expands, and if not, its flat summary.
///
/// NOTE: How expansion left a walk over the whole document before printing
/// Folding it into the IR builder, by tracking groups while elements are written, did not pay off:
/// - #22851 tracked open groups in the buffer's `write_element` and precomputed `Interned::will_break`:
///   CodSpeed regressed by about 5% on `types.ts` and `RadixUIAdoptionSection.jsx`.
/// - #27556 found recording per-group data while writing slower for every language than doing it in that walk.
/// - Precomputing `will_break` alone at intern time costs about 4-5% instructions on the same files,
///   because most interned content is never queried.
/// - Every builder writes through `Formatter::write_element`, so any per-element check there lands on the hottest path,
///   and some paths bypass it (`intern_exact`, `take_tail`, `Formatter::replace_end`, `clean_interned`, embedded and raw IR).
///
/// What paid off instead works on the final IR, in the printer:
/// - The analysis of a group stops at the first element that expands it, and the groups after that point
///   are analyzed when the printer gets to them, so an expanded group costs about what it did in that walk.
/// - A group that does not expand is noted with a flat summary (its width and edges),
///   which lets a fits measurement skip it in O(1): that is where the time comes back, not in the walk itself
///   (moving the walk alone, without the skip, cost about 3% instructions on JS).
/// - Analyzing every group up front instead (every best fitting variant), with the same summaries,
///   cost about 7% more time on JS and on YAML with `proseWrap: always` than analyzing each group when the printer reaches it:
///   the difference is the content that is never printed (the variants not chosen, the content left out).
/// - A measurement notes the mode of every group with an id it walks into, and a conditional content before its group
///   only printed because of such a note; a skip leaves the same notes as a walk (`FitsMeasurer::skip_flat_group`).
/// - The IR converted to a Prettier Doc (`Formatted::into_final_document`) needs no walk either:
///   each element that expands a group converts to a `break-parent`, which Prettier propagates itself.
/// - Compare instruction counts (as CodSpeed does), not wall time.
#[derive(Debug, Default)]
pub struct Analyzer<'a> {
    frames: Vec<Frame<'a>>,
    visits: u32,
    /// The groups of the open `indent_if_group_breaks`
    indent_if_breaks: Vec<GroupId>,
}

impl<'a> Analyzer<'a> {
    /// Decides whether `group` expands, and if not, notes its flat summary and those of the groups in it.
    /// `current` starts with the group's content; `rest` are the slices that follow it, in order.
    ///
    /// The walk ends at the first element that expands the group:
    /// the groups open there expand too, and the groups after it are analyzed when the printer gets to them.
    #[inline(never)]
    pub fn analyze_group(
        &mut self,
        group: &'a Group,
        current: &'a [FormatElement<'a>],
        rest: impl Iterator<Item = &'a [FormatElement<'a>]>,
    ) {
        self.frames.clear();
        self.visits = 0;
        self.indent_if_breaks.clear();
        self.frames.push(Frame {
            kind: FrameKind::Group(group),
            saved: Flat::EMPTY,
            visit: 0,
            start: 0,
        });
        let mut flat = Flat::EMPTY;
        for slice in std::iter::once(current).chain(rest) {
            let visit = self.visits;
            self.visits += 1;
            match self.walk(slice, flat, visit, 0) {
                Walk::End(end) => flat = end,
                Walk::Closed => return,
                Walk::Expands => return self.expand(0),
            }
        }
        // Unclosed
        while let Some(frame) = self.frames.pop() {
            flat = Self::end(frame, flat, None);
        }
    }

    /// Expands the groups open from `from` on, and closes them.
    #[cold]
    #[inline(never)]
    fn expand(&mut self, from: usize) {
        for frame in self.frames.drain(from..) {
            if let FrameKind::Group(group) = frame.kind {
                let mode = group.bits() & MODE_MASK;
                let mode = if mode == 0 { super::tag::GroupMode::Propagated as u32 } else { mode };
                group.set_bits(mode | COMPUTED);
            }
        }
    }

    /// Walks `slice` until the number of open frames is down to `until`.
    fn walk(
        &mut self,
        slice: &'a [FormatElement<'a>],
        mut flat: Flat,
        visit: u32,
        until: usize,
    ) -> Walk {
        let mut i = 0;
        while let Some(element) = slice.get(i) {
            i += 1;
            match element {
                FormatElement::Token { text } => {
                    flat.text(u32::try_from(text.len()).unwrap_or(u32::MAX));
                }
                FormatElement::Text { width, .. } => {
                    if width.is_multiline() {
                        if width.propagates_expand() {
                            return Walk::Expands;
                        }
                        flat.0 |= UNKNOWN;
                    } else {
                        flat.text(width.value());
                    }
                }
                FormatElement::Space => flat.space(),
                FormatElement::Line(mode) => match mode {
                    LineMode::Soft => {}
                    LineMode::SoftOrSpace => flat.line(),
                    _ => {
                        if mode.propagates_expand() {
                            return Walk::Expands;
                        }
                        flat.0 |= UNKNOWN;
                    }
                },
                FormatElement::ExpandParent => return Walk::Expands,
                // A placeholder never reaches the printer: the normal path asserts it
                FormatElement::LineSuffixBoundary
                | FormatElement::TailwindClass(_)
                | FormatElement::EmbedPlaceholder(_) => {
                    flat.0 |= UNKNOWN;
                }
                FormatElement::Interned(content) => {
                    // Walked at every reference, not cached per `Interned`:
                    // content shared through n levels of `Interned` with two references each is walked 2^n times
                    // when no group in it caches its summary (none known; deep member chains time as before).
                    // Upgrade path: cache whether an `Interned` expands, and its summary, by its pointer
                    let visit = self.visits;
                    self.visits += 1;
                    match self.walk(content, flat, visit, until) {
                        Walk::End(end) => flat = end,
                        stop => return stop,
                    }
                }
                FormatElement::BestFitting(best_fitting) => {
                    // Flat, it prints as its most flat variant.
                    // The other variants are analyzed when the printer gets to them.
                    let open = self.frames.len();
                    self.frames.push(Frame {
                        kind: FrameKind::Variant,
                        saved: flat,
                        visit: u32::MAX,
                        start: 0,
                    });
                    let visit = self.visits;
                    self.visits += 1;
                    if let Walk::End(mut end) =
                        self.walk(best_fitting.most_flat(), Flat::EMPTY, visit, usize::MAX)
                    {
                        while self.frames.len() > open {
                            let frame = self.frames.pop().unwrap();
                            end = Self::end(frame, end, None);
                        }
                        flat = end;
                    } else {
                        // A variant that expands is not printed flat
                        self.expand(open + 1);
                        self.frames.truncate(open);
                        flat.0 |= UNKNOWN;
                    }
                }
                FormatElement::Tag(tag) => match tag {
                    Tag::StartGroup(group) => {
                        let bits = group.bits();
                        if bits & MODE_MASK != 0 {
                            return Walk::Expands;
                        }
                        let in_indent_if_breaks = !self.indent_if_breaks.is_empty();
                        if in_indent_if_breaks
                            && group.id().is_some_and(|id| self.indent_if_breaks.contains(&id))
                        {
                            // The group of an open `indent_if_group_breaks`, printed between its tags:
                            // its mode can change in between, and the end tag then leaves an indent behind
                            // that only the normal path tracks. No open group gets a summary
                            self.unknown_up_to_the_root(&mut flat);
                        }
                        if let Some(len) = group.computed_len()
                            && ends_group_at(slice, i, len)
                            && (!in_indent_if_breaks || bits & NESTED_IDS == 0)
                        {
                            i += len + 1;
                            flat.then_group(group, Flat::unpack(group));
                            continue;
                        }
                        self.frames.push(Frame {
                            kind: FrameKind::Group(group),
                            saved: flat,
                            visit,
                            start: i,
                        });
                        flat = Flat::EMPTY;
                    }
                    Tag::EndGroup => {
                        if let Some(&frame @ Frame { kind: FrameKind::Group(_), .. }) =
                            self.frames.last()
                        {
                            self.frames.pop();
                            let len = (frame.visit == visit).then(|| i - 1 - frame.start);
                            flat = Self::end(frame, flat, len);
                            if self.frames.len() == until {
                                return Walk::Closed;
                            }
                        }
                    }
                    Tag::StartConditionalContent(_) | Tag::StartLineSuffix => {
                        let kind = match tag {
                            Tag::StartConditionalContent(condition)
                                if condition.group_id.is_none() =>
                            {
                                if condition.mode == PrintMode::Flat {
                                    FrameKind::IfFlat
                                } else {
                                    FrameKind::IfExpanded
                                }
                            }
                            // A line suffix, or a condition on another group's mode
                            _ => FrameKind::Opaque,
                        };
                        self.frames.push(Frame { kind, saved: flat, visit, start: 0 });
                        flat = Flat::EMPTY;
                    }
                    Tag::EndConditionalContent | Tag::EndLineSuffix => {
                        if let Some(&frame) = self.frames.last()
                            && matches!(
                                frame.kind,
                                FrameKind::IfFlat | FrameKind::IfExpanded | FrameKind::Opaque
                            )
                        {
                            self.frames.pop();
                            flat = Self::end(frame, flat, None);
                            // Ends in another slice than it starts:
                            // what skips content left out when flat scans one slice (`end_of_left_out`),
                            // so no open group gets a summary, through a left-out content that drops this one's too
                            if frame.visit != visit {
                                self.unknown_up_to_the_root(&mut flat);
                            }
                        } else if matches!(tag, Tag::EndLineSuffix) {
                            // It ends a line suffix outside: not printed as written when flat
                            flat.0 |= UNKNOWN;
                        }
                    }
                    Tag::StartIndentIfGroupBreaks(id) => self.indent_if_breaks.push(*id),
                    Tag::EndIndentIfGroupBreaks(id) => {
                        if self.indent_if_breaks.last() == Some(id) {
                            self.indent_if_breaks.pop();
                        }
                    }
                    // What these do when no line breaks is not looked into: no summary.
                    // A level `dedent` is not neutral either: with no indention to drop it still restores
                    // the one an enclosing `dedent` dropped (`end_dedent`), for the lines after it
                    Tag::StartHostFrame(_)
                    | Tag::StartHostPart(_)
                    | Tag::StartPrefix(_)
                    | Tag::StartDedent(DedentMode::Level)
                    | Tag::EndDedent(DedentMode::Level) => {
                        flat.0 |= UNKNOWN;
                    }
                    // They act on line breaks only (or end a scope above), so not when flat.
                    // Listed, not `_`: a new tag has to be decided here and in `Printer::print_flat`
                    Tag::StartIndent
                    | Tag::EndIndent
                    | Tag::StartAlign(_)
                    | Tag::EndAlign
                    | Tag::EndPrefix
                    | Tag::StartDedent(DedentMode::Root)
                    | Tag::EndDedent(DedentMode::Root)
                    | Tag::StartFill
                    | Tag::EndFill
                    | Tag::StartEntry
                    | Tag::EndEntry
                    | Tag::StartLabelled(_)
                    | Tag::EndLabelled
                    | Tag::StartMarkAsRoot(_)
                    | Tag::EndMarkAsRoot
                    | Tag::EndHostFrame
                    | Tag::EndHostPart => {}
                },
            }
        }
        Walk::End(flat)
    }

    /// Marks `flat` and every open frame's content as unknown, so that no open group gets a summary,
    /// not even through a conditional content left out when flat, which drops what it holds.
    fn unknown_up_to_the_root(&mut self, flat: &mut Flat) {
        flat.0 |= UNKNOWN;
        for frame in &mut self.frames {
            frame.saved.0 |= UNKNOWN;
        }
    }

    /// Ends `frame`, whose content's summary is `inner`: returns the enclosing content's summary.
    #[inline]
    fn end(frame: Frame<'a>, inner: Flat, len: Option<usize>) -> Flat {
        let mut flat = frame.saved;
        match frame.kind {
            FrameKind::Group(group) => {
                // A group analyzed again, from another slice (a flushed line suffix), gets no length:
                // it loses its summary, and is measured element by element from then on
                group.set_bits((group.bits() & MODE_MASK) | inner.pack(len));
                flat.then_group(group, inner);
            }
            FrameKind::IfFlat | FrameKind::Variant => flat.then(inner),
            FrameKind::IfExpanded => {}
            FrameKind::Opaque => flat.0 |= UNKNOWN,
        }
        flat
    }
}
