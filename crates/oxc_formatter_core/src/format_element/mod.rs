pub mod debug;
pub mod document;
pub(crate) mod formatted;
pub(crate) mod group_id;
pub mod tag;
mod thin;

// #[cfg(target_pointer_width = "64")]
// use biome_rowan::static_assert;
use std::hash::{Hash, Hasher};
use std::ptr;
use std::{borrow::Cow, ops::Deref};

use unicode_width::UnicodeWidthStr;

use oxc_allocator::ArenaVec;

use crate::{IndentWidth, LineWidth};

use self::tag::{LabelId, Tag, TagKind};
use self::thin::ThinSlice;
pub use self::thin::ThinStr;

// `FormatElement` must have the same layout in debug and release builds.
//
// So that memory measurements taken with `debug-assertions` enabled (`cargo allocs` runs with the `coverage` profile) reflect release layouts.
// That is why `GroupId` and `LabelId` keep their debug names in side tables instead of inline fields.
//
// It is 16 bytes on both 64-bit and 32-bit platforms, as the largest payloads fit after the 1-byte tag:
// `Text` (a 4-aligned 12-byte `ThinStr` and a 3-byte `TextWidth`) and `Tag` (12 bytes, 4-aligned).
const _: () = assert!(size_of::<FormatElement>() == 16, "`FormatElement` size exceeds 16 bytes");

/// Language agnostic IR for formatting source code.
///
/// Use the helper functions like [crate::builders::space], [crate::builders::soft_line_break] etc. defined in this file to create elements.
#[derive(Clone, Eq, PartialEq)]
pub enum FormatElement<'a> {
    /// A space token, see [crate::builders::space] for documentation.
    Space,
    /// A new line, see [crate::builders::soft_line_break], [crate::builders::hard_line_break], and [crate::builders::soft_line_break_or_space] for documentation.
    Line(LineMode),

    /// Forces the parent group to print in expanded mode.
    ExpandParent,

    /// A ASCII only Token that contains no line breaks or tab characters.
    Token { text: ThinStr<'static> },

    /// An arbitrary text that can contain tabs, newlines, and unicode characters.
    Text { text: ThinStr<'a>, width: TextWidth },

    /// Prevents that line suffixes move past this boundary. Forces the printer to print any pending
    /// line suffixes, potentially by inserting a hard line break.
    LineSuffixBoundary,

    /// An interned format element. Useful when the same content must be emitted multiple times to avoid
    /// deep cloning the IR when using the `best_fitting!` macro or `if_group_fits_on_line` and `if_group_breaks`.
    Interned(Interned<'a>),

    /// A list of different variants representing the same content. The printer picks the best fitting content.
    /// Line breaks inside of a best fitting don't propagate to parent groups.
    BestFitting(BestFittingElement<'a>),

    /// A [Tag] that marks the start/end of some content to which some special formatting is applied.
    Tag(Tag),

    /// A Tailwind CSS class sorting marker.
    /// The usize is an index into the collected tailwind classes array.
    /// During printing, this will be replaced with the sorted class name.
    TailwindClass(usize),

    /// An embedded-language interpolation placeholder.
    /// The `u32` is the host's expression index (0-based, e.g. the Nth `${expr}` of a css-in-js template).
    /// The host that embeds this IR MUST replace the marker with the interpolation before the document is printed;
    /// it is not meant to reach the printer (which `debug_assert`s if one survives).
    EmbedPlaceholder(u32),
}

impl std::fmt::Debug for FormatElement<'_> {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            FormatElement::Space => fmt.write_str("Space"),
            FormatElement::Line(mode) => fmt.debug_tuple("Line").field(mode).finish(),
            FormatElement::ExpandParent => fmt.write_str("ExpandParent"),
            FormatElement::Token { text } => fmt.debug_tuple("Token").field(text).finish(),
            FormatElement::Text { text, .. } => fmt.debug_tuple("Text").field(text).finish(),
            FormatElement::LineSuffixBoundary => fmt.write_str("LineSuffixBoundary"),
            FormatElement::BestFitting(best_fitting) => {
                fmt.debug_tuple("BestFitting").field(&best_fitting).finish()
            }
            FormatElement::Interned(interned) => fmt.debug_list().entries(&**interned).finish(),
            FormatElement::Tag(tag) => fmt.debug_tuple("Tag").field(tag).finish(),
            FormatElement::TailwindClass(index) => {
                fmt.debug_tuple("TailwindClass").field(index).finish()
            }
            FormatElement::EmbedPlaceholder(index) => {
                fmt.debug_tuple("EmbedPlaceholder").field(index).finish()
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum LineMode {
    /// See [crate::builders::soft_line_break_or_space] for documentation.
    SoftOrSpace,
    /// See [crate::builders::soft_line_break] for documentation.
    Soft,
    /// See [crate::builders::hard_line_break] for documentation.
    Hard,
    /// See [crate::builders::Line::without_expand_parent] for documentation.
    HardWithoutExpand,
    /// See [crate::builders::empty_line] for documentation.
    Empty,
    /// See [crate::builders::Line::without_expand_parent] for documentation.
    EmptyWithoutExpand,
    /// See [crate::builders::exact_line_breaks] for documentation.
    ExactLineBreaks(std::num::NonZeroU32),
    /// See [crate::builders::literal_line_break] for documentation.
    Literal,
}

impl LineMode {
    /// The line always prints as a line break, regardless of print mode.
    pub const fn will_break(self) -> bool {
        matches!(
            self,
            LineMode::Hard
                | LineMode::HardWithoutExpand
                | LineMode::Empty
                | LineMode::EmptyWithoutExpand
                | LineMode::ExactLineBreaks(_)
                | LineMode::Literal
        )
    }

    /// The line forces enclosing groups to expand at build time.
    /// See `Document::propagate_expand`:
    /// every always-breaking mode except the `without_expand_parent` ones.
    pub const fn propagates_expand(self) -> bool {
        self.will_break()
            && !matches!(self, LineMode::HardWithoutExpand | LineMode::EmptyWithoutExpand)
    }

    /// [Self::Empty] or [Self::EmptyWithoutExpand]: prints like [crate::builders::empty_line].
    pub const fn is_empty_line(self) -> bool {
        matches!(self, LineMode::Empty | LineMode::EmptyWithoutExpand)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum PrintMode {
    /// Omits any soft line breaks
    Flat,
    /// Prints soft line breaks as line breaks
    Expanded,
}

impl PrintMode {
    pub const fn is_flat(self) -> bool {
        matches!(self, PrintMode::Flat)
    }
}

#[derive(Clone)]
pub struct Interned<'a>(ThinSlice<'a, FormatElement<'a>>);

impl<'a> Interned<'a> {
    pub(crate) fn new(content: ArenaVec<'a, FormatElement<'a>>) -> Self {
        Self(ThinSlice::new(content.into_arena_slice()))
    }
}

impl PartialEq for Interned<'_> {
    fn eq(&self, other: &Interned<'_>) -> bool {
        ptr::eq(self.0.get(), other.0.get())
    }
}

impl Eq for Interned<'_> {}

impl Hash for Interned<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.as_ptr().addr().hash(state);
    }
}

impl std::fmt::Debug for Interned<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl<'a> Deref for Interned<'a> {
    type Target = [FormatElement<'a>];

    fn deref(&self) -> &Self::Target {
        self.0.get()
    }
}

const LINE_SEPARATOR: char = '\u{2028}';

const PARAGRAPH_SEPARATOR: char = '\u{2029}';

pub const LINE_TERMINATORS: [char; 3] = ['\r', LINE_SEPARATOR, PARAGRAPH_SEPARATOR];

/// Replace the line terminators matching the provided list with "\n"
/// since its the only line break type supported by the printer
pub fn normalize_newlines<const N: usize>(text: &str, terminators: [char; N]) -> Cow<'_, str> {
    // Searched by the terminators' first UTF-8 bytes, all at once:
    // a `[char; N]` pattern would decode every char in between
    const { assert!(N >= 1 && N <= 3) };
    let bytes = text.as_bytes();
    let first_bytes = terminators.map(|c| c.encode_utf8(&mut [0; 4]).as_bytes()[0]);
    let find = |from: usize| {
        let found = if N == 1 {
            memchr::memchr(first_bytes[0], &bytes[from..])
        } else {
            let byte = |i: usize| first_bytes[i.min(N - 1)];
            memchr::memchr3(byte(0), byte(1), byte(2), &bytes[from..])
        };
        found.map(|i| from + i)
    };

    let mut result = String::new();
    let mut last_end = 0;
    let mut from = 0;
    while let Some(start) = find(from) {
        // A first UTF-8 byte starts a char, so `start` is a char boundary
        let Some(terminator) = terminators.into_iter().find(|&c| text[start..].starts_with(c))
        else {
            // Another char with the same first byte
            from = start + 1;
            continue;
        };
        if last_end == 0 {
            // Never longer than `text`
            result.reserve(text.len());
        }
        result.push_str(&text[last_end..start]);
        result.push('\n');
        last_end = start + terminator.len_utf8();
        // `\r\n` is one line break
        if terminator == '\r' && bytes.get(last_end) == Some(&b'\n') {
            last_end += 1;
        }
        from = last_end;
    }

    // Nothing matched
    if last_end == 0 {
        return Cow::Borrowed(text);
    }
    result.push_str(&text[last_end..]);
    Cow::Owned(result)
}

impl<'a> FormatElement<'a> {
    /// Creates a [FormatElement::Token].
    ///
    /// `text` must be ASCII without line breaks or tabs, as the printer counts its width as its length.
    /// Unlike [crate::builders::token], this is not checked, so that it can be `const`.
    #[inline]
    pub const fn token(text: &'static str) -> Self {
        FormatElement::Token { text: ThinStr::new(text) }
    }

    /// Creates a [FormatElement::Text], measuring its width.
    #[inline]
    pub fn text(text: &'a str, indent_width: IndentWidth) -> Self {
        FormatElement::Text {
            text: ThinStr::new(text),
            width: TextWidth::from_text(text, indent_width),
        }
    }

    /// Creates a [FormatElement::Text] a fits scan measures whole ([`TextWidth::measured_in_full`]):
    /// the IR counterpart of Prettier's plain string doc holding a line break, which `fits`
    /// measures by `getStringWidth` and no group breaks on (`propagateBreaks` reads no string).
    #[inline]
    pub fn text_measured_in_full(text: &'a str, indent_width: IndentWidth) -> Self {
        let width =
            TextWidth::from_text(text, indent_width).without_expand_parent().measured_in_full();
        FormatElement::Text { text: ThinStr::new(text), width }
    }
}

impl FormatElements for FormatElement<'_> {
    fn will_break(&self) -> bool {
        match self {
            FormatElement::ExpandParent => true,
            FormatElement::Tag(Tag::StartGroup(group)) => !group.mode().is_flat(),
            FormatElement::Line(line_mode) => line_mode.will_break(),
            // NOTE: intentionally `propagates_expand`, not a will-break analogue:
            // a `without_expand_parent` text's embedded newlines don't count as breaking here,
            // while a `HardWithoutExpand` LINE does (the line above)
            FormatElement::Text { text: _, width } => width.propagates_expand(),
            FormatElement::Interned(interned) => interned.will_break(),
            // Traverse into the most flat version because the content is guaranteed to expand when even
            // the most flat version contains some content that forces a break.
            FormatElement::BestFitting(best_fitting) => best_fitting.most_flat().will_break(),
            // `FormatElement::Token` cannot contain line breaks
            FormatElement::Token { .. }
            | FormatElement::LineSuffixBoundary
            | FormatElement::Space
            | FormatElement::Tag(_)
            | FormatElement::TailwindClass(_)
            | FormatElement::EmbedPlaceholder(_) => false,
        }
    }

    fn may_directly_break(&self) -> bool {
        matches!(self, FormatElement::Line(_))
    }

    fn has_label(&self, label_id: LabelId) -> bool {
        match self {
            FormatElement::Tag(Tag::StartLabelled(actual)) => *actual == label_id,
            FormatElement::Interned(interned) => interned.deref().has_label(label_id),
            _ => false,
        }
    }

    fn start_tag(&self, _: TagKind) -> Option<&Tag> {
        None
    }

    fn end_tag(&self, kind: TagKind) -> Option<&Tag> {
        match self {
            FormatElement::Tag(tag) if tag.kind() == kind && tag.is_end() => Some(tag),
            _ => None,
        }
    }
}

/// Provides the printer with different representations for the same element so that the printer
/// can pick the best fitting variant.
///
/// Best fitting is defined as the variant that takes the most horizontal space but fits on the line.
#[derive(Clone, Eq, PartialEq)]
pub struct BestFittingElement<'a> {
    /// The different variants for this element.
    /// The first element is the one that takes up the most space horizontally (the most flat),
    /// The last element takes up the least space horizontally (but most horizontal space).
    variants: ThinSlice<'a, &'a [FormatElement<'a>]>,
}

impl<'a> BestFittingElement<'a> {
    /// Creates a new best fitting IR with the given variants. The method itself isn't unsafe
    /// but it is to discourage people from using it because the printer will panic if
    /// the slice doesn't contain at least the least and most expanded variants.
    ///
    /// You're looking for a way to create a `BestFitting` object, use the `best_fitting![least_expanded, most_expanded]` macro.
    ///
    /// ## Safety
    /// The slice must contain at least two variants.
    #[doc(hidden)]
    pub unsafe fn from_vec_unchecked(variants: ArenaVec<'a, &'a [FormatElement<'a>]>) -> Self {
        debug_assert!(
            variants.len() >= 2,
            "Requires at least the least expanded and most expanded variants"
        );

        Self { variants: ThinSlice::new(variants.into_arena_slice()) }
    }

    /// Returns the most expanded variant
    ///
    /// # Panics
    ///
    /// Panics if there are no variants. The constructor guarantees at least two variants.
    pub fn most_expanded(&self) -> &[FormatElement<'a>] {
        self.variants.last().expect(
            "Most contain at least two elements, as guaranteed by the best fitting builder.",
        )
    }

    /// Splits the variants into the most expanded and the remaining flat variants
    pub fn split_to_most_expanded_and_flat_variants(
        &self,
    ) -> (&&[FormatElement<'a>], &[&[FormatElement<'a>]]) {
        // SAFETY: We have already asserted that there are at least two variants for creating this struct.
        unsafe { self.variants.split_last().unwrap_unchecked() }
    }

    pub fn variants(&self) -> &'a [&'a [FormatElement<'a>]] {
        self.variants.get()
    }

    /// Returns the least expanded variant
    ///
    /// # Panics
    ///
    /// Panics if there are no variants. The constructor guarantees at least two variants.
    pub fn most_flat(&self) -> &[FormatElement<'a>] {
        self.variants.first().expect(
            "Most contain at least two elements, as guaranteed by the best fitting builder.",
        )
    }
}

impl std::fmt::Debug for BestFittingElement<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.variants.fmt(f)
    }
}

pub trait FormatElements {
    /// Returns true if this [FormatElement] is guaranteed to break across multiple lines by the printer.
    /// This is the case if this format element recursively contains a:
    /// * [crate::builders::empty_line] or [crate::builders::hard_line_break]
    /// * A token containing '\n'
    ///
    /// Use this with caution, this is only a heuristic and the printer may print the element over multiple
    /// lines if this element is part of a group and the group doesn't fit on a single line.
    fn will_break(&self) -> bool;

    /// Returns true if this [FormatElement] has the potential to break across multiple lines when printed.
    /// This is the case _only_ if this format element recursively contains a [FormatElement::Line].
    ///
    /// It's possible for [FormatElements::will_break] to return true while this function returns false,
    /// such as when the group contains a [crate::builders::expand_parent] or some text within the group
    /// contains a newline. Neither of those cases directly contain a [FormatElement::Line], and so they
    /// do not _directly_ break.
    fn may_directly_break(&self) -> bool;

    /// Returns true if the element has the given label.
    fn has_label(&self, label: LabelId) -> bool;

    /// Returns the start tag of `kind` if:
    /// * the last element is an end tag of `kind`.
    /// * there's a matching start tag in this document (may not be true if this slice is an interned element and the `start` is in the document storing the interned element).
    fn start_tag(&self, kind: TagKind) -> Option<&Tag>;

    /// Returns the end tag if:
    /// * the last element is an end tag of `kind`
    fn end_tag(&self, kind: TagKind) -> Option<&Tag>;
}

/// New-type wrapper for a text Unicode width. Mainly to prevent access to the inner value.
///
/// ## Representation
///
/// Uses 3 bytes, a `u8` for two flags and a `u16` for the width value:
///
/// - Flag bit 0: Multiline flag (1 = multiline, 0 = single line)
/// - Flag bit 1: No-expand flag (1 = multiline text that does not expand enclosing groups)
///
/// 3 bytes fit next to the tag of [`FormatElement::Text`], which keeps the element at 16 bytes.
/// Keeping the width as a `u16` lets it be read with one load (on x86-64 and arm64, which allow unaligned loads),
/// instead of assembling it from bytes.
/// The maximum representable width is `u16::MAX`, larger widths saturate to it.
///
/// Saturating does not change how the printer breaks lines, as it only compares widths with the print width,
/// which is below the maximum for any [`LineWidth`] (asserted below).
/// Code that uses a width for more than that (e.g. padding table columns) measures it with [`text_width`].
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(C, packed)]
pub struct TextWidth {
    flags: u8,
    width: u16,
}

const _: () = assert!(
    (LineWidth::MAX as u32) < TextWidth::MAX_WIDTH,
    "`LineWidth::MAX` exceeds the maximum `TextWidth`, saturated widths would change the output"
);

/// Every byte in `0x20..=0x7E` is a single-width ASCII character,
/// so display width equals byte length and the text is guaranteed single-line.
fn is_all_printable_ascii(s: &str) -> bool {
    // Without an early exit, so that it vectorizes
    s.bytes().fold(true, |all, b| all & matches!(b, 0x20..=0x7e))
}

impl TextWidth {
    /// Bit mask for the multiline flag
    const MULTILINE_MASK: u8 = 1;

    /// Bit mask for the "multiline but does not expand enclosing groups" flag.
    /// Equivalent to Prettier's `literallineWithoutBreakParent`: the newlines still
    /// print literally, but `Document::propagate_expand` / `will_break` ignore them.
    const NO_EXPAND_MASK: u8 = 1 << 1;

    /// Bit mask for the "a fits scan measures the whole text" flag.
    /// Prettier's `fits` measures a plain string doc by `getStringWidth` — its whole
    /// text, the line breaks in it included — while the default here measures a
    /// multiline text only up to its first line break (as `literallineWithoutBreakParent`
    /// makes Prettier stop at the literal line).
    const MEASURE_FULL_MASK: u8 = 1 << 2;

    /// The maximum width value, larger widths saturate to it
    const MAX_WIDTH: u32 = u16::MAX as u32;

    /// Encodes width and multiline flag, saturating the width.
    #[inline]
    const fn encode(width: u32, multiline: bool) -> Self {
        let width = if width > Self::MAX_WIDTH { Self::MAX_WIDTH } else { width };

        #[expect(clippy::cast_possible_truncation)]
        Self { flags: if multiline { Self::MULTILINE_MASK } else { 0 }, width: width as u16 }
    }

    /// Creates a single-line text width.
    #[inline]
    pub(crate) const fn single(width: u32) -> Self {
        Self::encode(width, false)
    }

    /// Returns the width value.
    #[inline]
    pub(crate) const fn value(self) -> u32 {
        self.width as u32
    }

    /// Calculates width from text, handling tabs, newlines, and Unicode.
    ///
    /// NOTE: Uses `UnicodeWidthStr::width()` for accurate emoji sequence handling.
    /// Counting by `char` can lead to incorrect widths for complex Unicode sequences.
    /// e.g. "🗑️" (U+1F5D1 U+FE0F) is a single emoji with width 2, but counting chars gives width 1.
    ///
    /// NOTE: Zero-width format characters (U+200B..U+200F, U+FEFF, ...) count as 0 here, Prettier counts them as 1
    /// (see FORMATTER_POLICY.md "Text width").
    /// Editors often render them visibly (e.g. VS Code highlights invisible characters),
    /// so counting them as 1 is a possible alignment.
    /// It needs a table of them, since `unicode-width` exposes no general category.
    pub(crate) fn from_text(text: &str, indent_width: IndentWidth) -> TextWidth {
        let (width, multiline) = Self::measure_text(text, indent_width);
        Self::encode(width, multiline)
    }

    /// Returns the width up to the first line break, and whether there is one.
    #[expect(clippy::cast_possible_truncation)]
    fn measure_text(text: &str, indent_width: IndentWidth) -> (u32, bool) {
        // Fast path for empty text
        if text.is_empty() {
            return (0, false);
        }

        // Excludes `\t`, `\n`, control bytes and multi-byte UTF-8,
        // those fall through to the scan below.
        if is_all_printable_ascii(text) {
            return (text.len() as u32, false);
        }

        let mut width = 0u32;
        let mut segment_start = 0;
        for (i, c) in text.char_indices() {
            match c {
                '\t' => {
                    width += text[segment_start..i].width() as u32;
                    width += u32::from(indent_width.value());
                    segment_start = i + 1; // Skip the tab character
                }
                '\n' => {
                    width += text[segment_start..i].width() as u32;
                    return (width, true);
                }
                _ => {}
            }
        }
        width += text[segment_start..].width() as u32;

        (width, false)
    }

    /// The width of the whole text, every line break in it 1 wide,
    /// as Prettier's `fits` measures a plain string doc: `getStringWidth` is the
    /// string's `.length` for ASCII text, its line breaks included.
    /// Read by a fits scan for a width marked [`Self::measured_in_full`].
    #[expect(clippy::cast_possible_truncation)]
    pub(crate) fn measure_text_in_full(text: &str, indent_width: IndentWidth) -> u32 {
        // Fast path: every byte is a single-width ASCII character, the line breaks too
        if is_all_printable_ascii(text) {
            return text.len() as u32;
        }

        // `measure_text`'s scan, run on: every line break counts 1 instead of ending the text
        let mut width = 0u32;
        let mut segment_start = 0;
        for (i, c) in text.char_indices() {
            match c {
                '\t' => {
                    width += text[segment_start..i].width() as u32;
                    width += u32::from(indent_width.value());
                    segment_start = i + 1; // Skip the tab character
                }
                '\n' => {
                    width += text[segment_start..i].width() as u32 + 1;
                    segment_start = i + 1;
                }
                _ => {}
            }
        }
        width += text[segment_start..].width() as u32;

        width
    }

    /// Creates width from a string known to not contain whitespace.
    /// More efficient than `from_text` when whitespace is guaranteed absent.
    #[expect(clippy::cast_possible_truncation)]
    pub(crate) fn from_non_whitespace_str(name: &str) -> TextWidth {
        if is_all_printable_ascii(name) {
            return Self::single(name.len() as u32);
        }
        Self::single(name.width() as u32)
    }

    /// Returns true if the text contains newlines.
    #[inline]
    pub(crate) const fn is_multiline(self) -> bool {
        (self.flags & Self::MULTILINE_MASK) != 0
    }

    /// Marks a multiline width so its newlines do NOT expand enclosing groups
    /// (Prettier's `literallineWithoutBreakParent`). No-op for single-line widths.
    #[must_use]
    #[inline]
    pub(crate) const fn without_expand_parent(self) -> Self {
        if self.is_multiline() {
            Self { flags: self.flags | Self::NO_EXPAND_MASK, width: self.width }
        } else {
            self
        }
    }

    /// Marks a multiline width so a fits scan measures the text's whole width
    /// instead of stopping at its first line break, as Prettier's `fits` measures
    /// a plain string doc by `getStringWidth`. No-op for single-line widths.
    /// The newlines still expand no group: [`Self::without_expand_parent`] stays as it is.
    #[must_use]
    #[inline]
    pub(crate) const fn measured_in_full(self) -> Self {
        if self.is_multiline() {
            Self { flags: self.flags | Self::MEASURE_FULL_MASK, width: self.width }
        } else {
            self
        }
    }

    /// Returns true if a fits scan measures the whole text:
    /// it contains newlines and is marked `measured_in_full`.
    #[inline]
    pub const fn measures_in_full(self) -> bool {
        (self.flags & (Self::MULTILINE_MASK | Self::MEASURE_FULL_MASK))
            == (Self::MULTILINE_MASK | Self::MEASURE_FULL_MASK)
    }

    /// Returns true if the text forces enclosing groups to expand:
    /// it contains newlines and is not marked `without_expand_parent`.
    #[inline]
    pub const fn propagates_expand(self) -> bool {
        (self.flags & (Self::MULTILINE_MASK | Self::NO_EXPAND_MASK)) == Self::MULTILINE_MASK
    }
}

/// The width of `text` up to its first line break, without saturating.
///
/// Measured as [FormatElement::text] does.
/// Use it where the width is used for more than comparing with the print width (e.g. table column padding).
pub fn text_width(text: &str, indent_width: IndentWidth) -> u32 {
    TextWidth::measure_text(text, indent_width).0
}

#[cfg(test)]
mod tests {
    use cow_utils::CowUtils;

    use super::*;

    fn indent_width(value: u8) -> IndentWidth {
        IndentWidth::try_from(value).expect("valid indent width")
    }

    #[test]
    fn normalize_newlines_edge_cases() {
        let texts = [
            "",
            "a",
            "a\nb",
            "\r",
            "\r\n",
            "\n\r",
            "\r\r",
            "\r\r\n",
            "\r\n\r\n",
            "a\rb\r\nc\nd",
            "a\r",
            "\ra",
            "あ\r\nい\rう",
            "\u{2028}\r\u{2029}",
            "\u{2028}\n",
            "…€\u{2028}…",
        ];
        for text in texts {
            let crlf = text.cow_replace("\r\n", "\n");
            let cr = crlf.cow_replace('\r', "\n");
            assert_eq!(normalize_newlines(text, ['\r']), cr, "{text:?}");
            let all = cr.cow_replace(&LINE_TERMINATORS[..], "\n");
            assert_eq!(normalize_newlines(text, LINE_TERMINATORS), all, "{text:?}");
        }
        // Chars sharing a terminator's first byte (`0xE2`) are not terminators
        assert!(matches!(normalize_newlines("a…€b", LINE_TERMINATORS), Cow::Borrowed(_)));
    }

    #[test]
    fn single_width_round_trips_zero() {
        let width = TextWidth::single(0);
        debug_assert_eq!(width.value(), 0);
        debug_assert!(!width.is_multiline());
    }

    #[test]
    fn multiline_sets_flag_without_touching_width() {
        let width = TextWidth::encode(3, true);
        debug_assert_eq!(width.value(), 3);
        debug_assert!(width.is_multiline());
    }

    #[test]
    fn from_text_saturates_but_text_width_does_not() {
        let text = "a".repeat(70_000);
        debug_assert_eq!(TextWidth::from_text(&text, indent_width(2)).value(), u32::from(u16::MAX));
        debug_assert_eq!(text_width(&text, indent_width(2)), 70_000);
    }

    #[test]
    fn from_text_uses_indent_width_for_tabs() {
        let width = TextWidth::from_text("\t", indent_width(4));
        debug_assert_eq!(width.value(), 4);
        debug_assert!(!width.is_multiline());
    }

    #[test]
    fn from_text_marks_multiline_on_newline() {
        let width = TextWidth::from_text("ab\nc", indent_width(2));
        debug_assert_eq!(width.value(), 2);
        debug_assert!(width.is_multiline());
    }

    #[test]
    fn from_non_whitespace_and_len_match() {
        let name = "hello";
        #[expect(clippy::cast_possible_truncation)]
        let name_len = name.len() as u32;
        debug_assert_eq!(TextWidth::from_non_whitespace_str(name).value(), name_len);
    }

    #[test]
    fn is_single_line_inverse_of_is_multiline() {
        let single = TextWidth::single(10);
        debug_assert!(!single.is_multiline());

        let multi = TextWidth::encode(10, true);
        debug_assert!(multi.is_multiline());
    }

    #[test]
    fn without_expand_parent_disables_propagation_keeping_width() {
        let multi = TextWidth::encode(3, true);
        debug_assert!(multi.propagates_expand());

        let no_expand = multi.without_expand_parent();
        debug_assert!(no_expand.is_multiline());
        debug_assert!(!no_expand.propagates_expand());
        debug_assert_eq!(no_expand.value(), 3);
    }

    #[test]
    fn without_expand_parent_is_noop_for_single_line() {
        let single = TextWidth::single(3);
        debug_assert!(!single.propagates_expand());
        debug_assert_eq!(single.without_expand_parent(), single);
    }

    #[test]
    fn measured_in_full_measures_whole_text_keeping_flags() {
        let full = TextWidth::from_text("ab\ncd", indent_width(2))
            .without_expand_parent()
            .measured_in_full();
        // The width stored stays the first line's; a fits scan reads the whole text
        debug_assert_eq!(full.value(), 2);
        debug_assert!(full.measures_in_full());
        debug_assert!(!full.propagates_expand());
    }

    #[test]
    fn measured_in_full_is_noop_for_single_line() {
        let single = TextWidth::single(3);
        debug_assert!(!single.measured_in_full().measures_in_full());
    }

    #[test]
    fn measure_text_in_full_counts_every_line_break_one_wide() {
        // Prettier's `getStringWidth` is a plain string's `.length`: line breaks included
        debug_assert_eq!(TextWidth::measure_text_in_full("ab\ncd", indent_width(2)), 5);
        debug_assert_eq!(TextWidth::measure_text_in_full("ab\ncd\nef", indent_width(2)), 8);
        // Single-line: the ordinary width
        debug_assert_eq!(TextWidth::measure_text_in_full("abcd", indent_width(2)), 4);
        // Tabs measure by the indent width, on every line
        debug_assert_eq!(
            TextWidth::measure_text_in_full("a\tb\nc", indent_width(4)),
            1 + 4 + 1 + 1 + 1
        );
        // Unicode measures by display width
        debug_assert_eq!(TextWidth::measure_text_in_full("你好\n", indent_width(2)), 5);
    }

    #[test]
    fn from_text_handles_unicode() {
        // Emoji width
        let width = TextWidth::from_text("👍", indent_width(2));
        debug_assert_eq!(width.value(), 2); // Most emojis are width 2
        debug_assert!(!width.is_multiline());

        // Chinese characters
        let width = TextWidth::from_text("你好", indent_width(2));
        debug_assert_eq!(width.value(), 4); // Each CJK char is width 2
        debug_assert!(!width.is_multiline());
    }

    #[test]
    fn from_text_handles_emoji_sequences() {
        use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

        // Emoji with variation selector: 🗑️ = U+1F5D1 + U+FE0F
        let emoji = "🗑️";

        // Counting by char gives wrong width
        let wrong: usize = emoji.chars().filter_map(UnicodeWidthChar::width).sum();
        debug_assert_eq!(wrong, 1);
        // Need to count by str for correct width
        debug_assert_eq!(emoji.width(), 2);
        // Verify `TextWidth` also gets it right
        let width = TextWidth::from_text(emoji, indent_width(2));
        debug_assert_eq!(width.value(), 2);

        // Emoji with text
        let width = TextWidth::from_text("🗑️ DELETE", indent_width(2));
        debug_assert_eq!(width.value(), 9); // 2 (emoji) + 1 (space) + 6 (DELETE)

        // Another emoji with variation selector: ⚠️ = U+26A0 + U+FE0F
        let width = TextWidth::from_text("⚠️", indent_width(2));
        debug_assert_eq!(width.value(), 2);
    }

    #[test]
    fn from_text_empty_returns_zero() {
        let width = TextWidth::from_text("", indent_width(2));
        debug_assert_eq!(width.value(), 0);
        debug_assert!(!width.is_multiline());
    }

    #[test]
    fn ascii_fast_path_is_byte_identical_to_slow_path() {
        use unicode_width::UnicodeWidthStr;

        // Reference: the original `from_text` scan, without the ASCII fast path.
        #[expect(clippy::cast_possible_truncation)]
        fn from_text_slow(text: &str, indent_width: IndentWidth) -> TextWidth {
            if text.is_empty() {
                return TextWidth::single(0);
            }
            let mut width = 0u32;
            let mut segment_start = 0;
            for (i, c) in text.char_indices() {
                match c {
                    '\t' => {
                        width += text[segment_start..i].width() as u32;
                        width += u32::from(indent_width.value());
                        segment_start = i + 1;
                    }
                    '\n' => {
                        width += text[segment_start..i].width() as u32;
                        return TextWidth::encode(width, true);
                    }
                    _ => {}
                }
            }
            width += text[segment_start..].width() as u32;
            TextWidth::single(width)
        }

        let cases = [
            "",
            "abc",
            "a b c",
            "className",
            "onClick",
            "~!@#$%^&*()_+-=[]{}|;':\",./<>?",
            " ",
            "  leading-and-trailing  ",
            "\t",
            "a\tb",
            "a\nb",
            "a\r\nb",
            "line1\nline2",
            "café",
            "日本語",
            "🗑️ DELETE",
            "⚠️",
            "a\u{0b}b", // vertical tab
            "a\u{0c}b", // form feed
            "a\u{7f}b", // DEL
            "\u{1f}",   // unit separator
            "mix café \t 日 \n end",
        ];
        let w = indent_width(4);
        for &s in &cases {
            debug_assert_eq!(
                TextWidth::from_text(s, w),
                from_text_slow(s, w),
                "from_text mismatch for {s:?}"
            );
        }

        // `from_non_whitespace_str` must equal an unconditional `UnicodeWidthStr::width`.
        let names = [
            "",
            "x",
            "className",
            "onClick",
            "snake_case_$id123",
            "~!@#",
            "café",
            "日本語",
            "🗑️",
            "a\u{7f}b",
            "\u{0b}",
        ];
        for &n in &names {
            #[expect(clippy::cast_possible_truncation)]
            let expected = TextWidth::single(n.width() as u32);
            debug_assert_eq!(
                TextWidth::from_non_whitespace_str(n),
                expected,
                "from_non_whitespace_str mismatch for {n:?}"
            );
        }
    }
}
