use std::{cell::Cell, num::NonZeroU8};

use crate::GroupId;

use super::PrintMode;

/// A Tag marking the start and end of some content to which some special formatting should be applied.
///
/// Tags always come in pairs of a start and an end tag and the styling defined by this tag
/// will be applied to all elements in between the start/end tags.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Tag {
    /// Indents the content one level deeper, see [crate::builders::indent] for documentation and examples.
    StartIndent,
    EndIndent,

    /// Variant of `Indent` that indents content by a number of spaces. For example, `Align(2)`
    /// indents any content following a line break by an additional two spaces.
    ///
    /// Nesting Aligns has the effect that all except the most inner align are handled as `Indent`.
    StartAlign(Align),
    EndAlign,

    /// Prints a string after the indention on every line break inside the content
    /// (Prettier's string `align("> ", doc)`), see [crate::builders::prefix_align] / [crate::builders::space_align].
    StartPrefix(Prefix),
    EndPrefix,

    /// Reduces the indention of the specified content either by one level or to the root, depending on the mode.
    /// Reverse operation of `Indent` and can be used to *undo* an `Align` for nested content.
    StartDedent(DedentMode),
    EndDedent(DedentMode),

    /// Creates a logical group where its content is either consistently printed:
    /// * on a single line: Omitting `LineMode::Soft` line breaks and printing spaces for `LineMode::SoftOrSpace`
    /// * on multiple lines: Printing all line breaks
    ///
    /// See [crate::builders::group] for documentation and examples.
    StartGroup(Group),
    EndGroup,

    /// Allows to specify content that gets printed depending on whatever the enclosing group
    /// is printed on a single line or multiple lines. See [crate::builders::if_group_breaks] for examples.
    StartConditionalContent(Condition),
    EndConditionalContent,

    /// Optimized version of [Tag::StartConditionalContent] for the case where some content
    /// should be indented if the specified group breaks.
    StartIndentIfGroupBreaks(GroupId),
    EndIndentIfGroupBreaks(GroupId),

    /// Concatenates multiple elements together with a given separator printed in either
    /// flat or expanded mode to fill the print width. Expect that the content is a list of alternating
    /// [element, separator] See [crate::Formatter::fill].
    StartFill,
    EndFill,

    /// Entry inside of a [Tag::StartFill]
    StartEntry,
    EndEntry,

    /// Delay the printing of its content until the next line break
    StartLineSuffix(LineSuffixMode),
    EndLineSuffix,

    /// Special semantic element marking the content with a label.
    /// This does not directly influence how the content will be printed.
    ///
    /// See [crate::builders::labelled] for documentation.
    StartLabelled(LabelId),
    EndLabelled,

    /// Marks the current indention as the root that [LineMode::Literal](super::LineMode::Literal)
    /// line breaks and [DedentMode::Root] dedents return to.
    /// See [crate::builders::mark_as_root] for documentation.
    /// `true` is an [crate::builders::embedded_root].
    StartMarkAsRoot(bool),
    EndMarkAsRoot,

    /// The host's dispatch depth. See [crate::builders::host_frame] for documentation.
    StartHostFrame(u8),
    EndHostFrame,

    /// The host's dispatch depth. See [crate::builders::host_part] for documentation.
    StartHostPart(u8),
    EndHostPart,
}

// `Tag` must fit next to the tag of [crate::FormatElement] (see the size assertion in `format_element/mod.rs`),
// so its payloads keep it 4-byte aligned: no `u64` or plain pointer (use `packed(4)` like [Prefix]).
const _: () = assert!(
    size_of::<Tag>() <= 12 && align_of::<Tag>() <= 4,
    "`Tag` exceeds 12 bytes or 4-byte alignment, `FormatElement` would exceed 16 bytes"
);

/// What a [Tag::StartLineSuffix] does where another line suffix already waits for the end of the line.
/// Only the printer knows: it decides whether a soft line in between broke.
#[derive(Debug, Copy, Clone, Default, Eq, PartialEq)]
pub struct LineSuffixMode {
    /// Behind a waiting one, it goes on a line of its own.
    pub(crate) apart: bool,
    /// With none waiting, it is no suffix: its content prints in place, and takes width.
    /// `will_break` looks into it, the propagation of a hard line break to the groups around does not.
    pub(crate) in_place: bool,
}

impl Tag {
    /// Returns `true` if `self` is any start tag.
    pub const fn is_start(&self) -> bool {
        matches!(
            self,
            Tag::StartIndent
                | Tag::StartAlign(_)
                | Tag::StartPrefix(_)
                | Tag::StartDedent(_)
                | Tag::StartGroup { .. }
                | Tag::StartConditionalContent(_)
                | Tag::StartIndentIfGroupBreaks(_)
                | Tag::StartFill
                | Tag::StartEntry
                | Tag::StartLineSuffix(_)
                | Tag::StartLabelled(_)
                | Tag::StartMarkAsRoot(_)
                | Tag::StartHostFrame(_)
                | Tag::StartHostPart(_)
        )
    }

    /// Returns `true` if `self` is any end tag.
    pub const fn is_end(&self) -> bool {
        !self.is_start()
    }

    pub const fn kind(&self) -> TagKind {
        use Tag::{
            EndAlign, EndConditionalContent, EndDedent, EndEntry, EndFill, EndGroup, EndHostFrame,
            EndHostPart, EndIndent, EndIndentIfGroupBreaks, EndLabelled, EndLineSuffix,
            EndMarkAsRoot, EndPrefix, StartAlign, StartConditionalContent, StartDedent, StartEntry,
            StartFill, StartGroup, StartHostFrame, StartHostPart, StartIndent,
            StartIndentIfGroupBreaks, StartLabelled, StartLineSuffix, StartMarkAsRoot, StartPrefix,
        };

        match self {
            StartIndent | EndIndent => TagKind::Indent,
            StartAlign(_) | EndAlign => TagKind::Align,
            StartPrefix(_) | EndPrefix => TagKind::Prefix,
            StartDedent(_) | EndDedent(_) => TagKind::Dedent,
            StartGroup(_) | EndGroup => TagKind::Group,
            StartConditionalContent(_) | EndConditionalContent => TagKind::ConditionalContent,
            StartIndentIfGroupBreaks(_) | EndIndentIfGroupBreaks(_) => TagKind::IndentIfGroupBreaks,
            StartFill | EndFill => TagKind::Fill,
            StartEntry | EndEntry => TagKind::Entry,
            StartLineSuffix(_) | EndLineSuffix => TagKind::LineSuffix,
            StartLabelled(_) | EndLabelled => TagKind::Labelled,
            StartMarkAsRoot(_) | EndMarkAsRoot => TagKind::MarkAsRoot,
            StartHostFrame(_) | EndHostFrame => TagKind::HostFrame,
            StartHostPart(_) | EndHostPart => TagKind::HostPart,
        }
    }
}

/// The kind of a [Tag].
///
/// Each start end tag pair has its own [tag kind](TagKind).
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum TagKind {
    Indent,
    Align,
    Prefix,
    Dedent,
    Group,
    ConditionalContent,
    IndentIfGroupBreaks,
    Fill,
    Entry,
    LineSuffix,
    Labelled,
    TailwindClass,
    MarkAsRoot,
    HostFrame,
    HostPart,
}

#[derive(Debug, Copy, Default, Clone, Eq, PartialEq)]
#[repr(u8)]
pub enum GroupMode {
    /// Print group in flat mode.
    #[default]
    Flat = 0,

    /// The group should be printed in expanded mode
    Expand = 1,

    /// Expand mode has been propagated from an enclosing group to this group.
    Propagated = 2,

    /// As [`GroupMode::Expand`], for a trial: see [`crate::builders::Group::trial`].
    Trial = 3,
}

impl GroupMode {
    pub const fn is_flat(self) -> bool {
        matches!(self, GroupMode::Flat)
    }
}

/// The bits of a [`Group`] that hold its [`GroupMode`].
pub(super) const MODE_MASK: u32 = 0b11;
/// The bit of a [`Group`] for [`Group::stays_broken`].
pub(super) const STAYS_BROKEN: u32 = 1 << 9;
/// The bits of a [`Group`] that are not the printer's notes.
pub(super) const OWN_MASK: u32 = MODE_MASK | STAYS_BROKEN;

#[derive(Default)]
pub struct Group {
    id: Option<GroupId>,
    /// The mode (the low 2 bits), [`STAYS_BROKEN`] and what the printer notes about the group (`format_element/flat.rs`).
    bits: Cell<u32>,
}

/// Keeps the group's own bits only, not the printer's notes: they describe the content after this start tag,
/// which a clone written into rewritten IR does not share.
/// (A mode the analysis propagated stays, as it did when a pre-print walk propagated it.)
impl Clone for Group {
    fn clone(&self) -> Self {
        Self { id: self.id, bits: Cell::new(self.bits.get() & OWN_MASK) }
    }
}

/// By id and own bits: the printer's notes are a cache.
impl PartialEq for Group {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.bits.get() & OWN_MASK == other.bits.get() & OWN_MASK
    }
}

impl Eq for Group {}

#[expect(
    clippy::missing_fields_in_debug,
    reason = "the printer's notes are a cache, as for `PartialEq`"
)]
impl std::fmt::Debug for Group {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Group")
            .field("id", &self.id)
            .field("mode", &Cell::new(self.mode()))
            .field("stays_broken", &self.stays_broken())
            .finish()
    }
}

impl Group {
    pub fn new() -> Self {
        Self { id: None, bits: Cell::new(0) }
    }

    #[must_use]
    pub fn with_id(mut self, id: Option<GroupId>) -> Self {
        self.id = id;
        self
    }

    #[must_use]
    pub fn with_mode(mut self, mode: GroupMode) -> Self {
        self.bits = Cell::new(self.bits.get() & STAYS_BROKEN | mode as u32);
        self
    }

    /// See [`crate::builders::Group::stays_broken`].
    #[must_use]
    pub(crate) fn with_stays_broken(self, stays_broken: bool) -> Self {
        let bits = self.bits.get() & !STAYS_BROKEN;
        self.bits.set(if stays_broken { bits | STAYS_BROKEN } else { bits });
        self
    }

    #[inline]
    pub(crate) fn stays_broken(&self) -> bool {
        self.bits.get() & STAYS_BROKEN != 0
    }

    #[inline]
    pub fn mode(&self) -> GroupMode {
        match self.bits.get() & MODE_MASK {
            0 => GroupMode::Flat,
            1 => GroupMode::Expand,
            2 => GroupMode::Propagated,
            _ => GroupMode::Trial,
        }
    }

    /// Expands the group while its IR is built, when what was written into it turns out to break
    /// (its mode becomes [`GroupMode::Propagated`], as if a line in it expanded it).
    ///
    /// Not after the printer analyzed it: what it noted for the groups around it would go stale.
    pub fn expand(&self) {
        debug_assert!(
            self.bits.get() & !OWN_MASK == 0,
            "`Group::expand` after the printer analyzed the group"
        );
        if self.mode() == GroupMode::Flat {
            self.bits.set(self.bits.get() | GroupMode::Propagated as u32);
        }
    }

    #[inline]
    pub(crate) fn bits(&self) -> u32 {
        self.bits.get()
    }

    #[inline]
    pub(crate) fn set_bits(&self, bits: u32) {
        self.bits.set(bits);
    }

    pub fn id(&self) -> Option<GroupId> {
        self.id
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum DedentMode {
    /// Reduces the indent by a level (if the current indent is > 0)
    Level,

    /// Reduces the indent to the root
    Root,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Condition {
    /// * Flat -> Omitted if the enclosing group is a multiline group, printed for groups fitting on a single line
    /// * Multiline -> Omitted if the enclosing group fits on a single line, printed if the group breaks over multiple lines.
    pub(crate) mode: PrintMode,

    /// The id of the group for which it should check if it breaks or not. The group must appear in the document
    /// before the conditional group (but doesn't have to be in the ancestor chain).
    pub(crate) group_id: Option<GroupId>,
}

impl Condition {
    pub fn new(mode: PrintMode) -> Self {
        Self { mode, group_id: None }
    }

    #[must_use]
    pub fn with_group_id(mut self, id: Option<GroupId>) -> Self {
        self.group_id = id;
        self
    }

    pub fn mode(&self) -> PrintMode {
        self.mode
    }

    pub fn group_id(&self) -> Option<GroupId> {
        self.group_id
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Align(pub(crate) NonZeroU8);

impl Align {
    pub fn new(count: NonZeroU8) -> Self {
        Self(count)
    }

    pub fn count(&self) -> NonZeroU8 {
        self.0
    }
}

/// The string a [Tag::StartPrefix] prints after the indention on every new line.
///
/// Prefixes are syntax tokens (`"> "`, `" * "`) or syntax columns ([Self::spaces]), so `'static`;
/// the double reference keeps the payload one pointer wide, and `packed(4)` keeps [Tag] 4-byte aligned
/// (see the size assertion next to [Tag]).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C, packed(4))]
pub struct Prefix(pub(crate) &'static &'static str);

/// The widest single space prefix, wider runs chain several (see [Prefix::spaces]).
const MAX_SPACES: usize = 32;

/// `SPACE_RUNS[n]` is `n` spaces, the `'static` storage [Prefix::spaces] points into.
static SPACE_RUNS: [&str; MAX_SPACES + 1] = {
    const SPACES: &str = "                                ";
    let mut runs = [""; MAX_SPACES + 1];
    let mut n = 0;
    while n <= MAX_SPACES {
        runs[n] = SPACES.split_at(n).0;
        n += 1;
    }
    runs
};

impl Prefix {
    /// A visible token prefix (`"> "`); spaces alone are [Self::spaces].
    pub fn new(text: &'static &'static str) -> Self {
        debug_assert!(
            !text.trim().is_empty() && !text.contains(['\n', '\t']),
            "a prefix is a visible token on its line (spaces alone are `Prefix::spaces`)"
        );
        Self(text)
    }

    /// `n` spaces that stay spaces under `useTabs`, unlike an `align` (Prettier's string align `" ".repeat(n)`),
    /// as the prefixes to nest, outermost first (none for `0`).
    pub fn spaces(n: usize) -> impl ExactSizeIterator<Item = Self> {
        (0..n.div_ceil(MAX_SPACES))
            .map(move |i| Self(&SPACE_RUNS[(n - i * MAX_SPACES).min(MAX_SPACES)]))
    }

    /// Whether this is a [Self::spaces] prefix, which a blank line trims entirely.
    pub fn is_spaces(self) -> bool {
        self.0.bytes().all(|b| b == b' ')
    }

    pub fn text(self) -> &'static str {
        self.0
    }
}

/// Identifies a label applied via [crate::builders::labelled].
///
/// The label's debug name lives in a side table, not an inline field,
/// to keep the layout of [crate::FormatElement] (which embeds `LabelId` through [`Tag::StartLabelled`]) identical
/// in debug and release builds. (See the size assertion in `format_element/mod.rs`.)
/// Registering the name also asserts that no two labels share a `value`.
#[derive(Eq, PartialEq, Copy, Clone)]
pub struct LabelId {
    value: u32,
}

impl std::fmt::Debug for LabelId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        #[cfg(debug_assertions)]
        if let Some(name) = debug_names::lookup(self.value) {
            return f.write_str(name);
        }
        write!(f, "#{}", self.value)
    }
}

impl LabelId {
    #[expect(clippy::needless_pass_by_value)] // The `Label` trait is unnecessary, would refactor it later.
    pub fn of<T: Label>(label: T) -> Self {
        let value = label.id();
        #[cfg(debug_assertions)]
        debug_names::record(value, label.debug_name());
        Self { value }
    }
}

#[cfg(debug_assertions)]
mod debug_names {
    use std::sync::Mutex;

    /// All `(value, name)` pairs ever registered.
    /// Labels are few (one `Label` impl per language with a handful of variants), so a linear scan is fine.
    static NAMES: Mutex<Vec<(u32, &'static str)>> = Mutex::new(Vec::new());

    pub(super) fn record(value: u32, name: &'static str) {
        let mut names = NAMES.lock().unwrap();
        if let Some((_, existing_name)) = names.iter().find(|(existing, _)| *existing == value) {
            assert_eq!(
                *existing_name, name,
                "Two labels with different names have the same `value` ({value}). Are you mixing labels of two different `LabelDefinition` or are the values returned by the `LabelDefinition` not unique?"
            );
        } else {
            names.push((value, name));
        }
    }

    pub(super) fn lookup(value: u32) -> Option<&'static str> {
        NAMES
            .lock()
            .unwrap()
            .iter()
            .find_map(|&(existing, name)| (existing == value).then_some(name))
    }
}

/// Defines the valid labels of a language. You want to have at most one implementation per formatter
/// project.
pub trait Label {
    /// Returns the `u32` uniquely identifying this specific label.
    fn id(&self) -> u32;

    /// Returns the name of the label that is shown in debug builds.
    fn debug_name(&self) -> &'static str;
}
