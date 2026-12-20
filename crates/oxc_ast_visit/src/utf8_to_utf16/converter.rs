use std::cmp::min;

use oxc_allocator::{Allocator, CloneIn};
use oxc_ast::ast::Program;
use oxc_span::Span;
use oxc_str::{Ident, JSStr, Str};
use oxc_syntax::module_record::{NameSpan, VisitMutModuleRecord};

use crate::VisitMut;

use super::Translation;

/// Offset converter, optimized for converting a sequence of offsets in ascending order.
///
/// ## Implementation details
///
/// At any time, one range of the source text is active.
/// This range starts at byte `range_start`, and is `range_len` bytes long.
/// The range describes a stretch of source text which contains only ASCII characters.
/// A UTF-8 offset within this range can be converted to UTF-16 offset with the formula
/// `utf16_offset = utf8_offset - range_start_utf8 + range_start_utf16`.
///
/// [`convert_offset`] has a very fast path for converting offsets in the current range.
///
/// If the offset is outside current range (either before it, or after it), the range containing that
/// offset is identified, and becomes the new current range.
///
/// Therefore, when converting a sequence of offsets in ascending order, the vast majority of
/// conversions will hit the fast path, as they'll be within the same range as the last offset.
/// When an offset is outside current range, there's a cost (`convert_offset_slow`),
/// but then the stretch of source text containing that offset becomes the current range,
/// and the next run of offsets which are before the end of that range will all hit the fast path again.
///
/// A converter created by [`Utf8ToUtf16::raw_transfer_converter`] also copies some strings
/// into the arena.
///
/// [`convert_offset`]: Self::convert_offset
/// [`Utf8ToUtf16::raw_transfer_converter`]: super::Utf8ToUtf16::raw_transfer_converter
pub struct Utf8ToUtf16Converter<'t, 'a> {
    /// Translation table
    translations: &'t [Translation],
    /// UTF-8 offset of start of current range
    range_start_utf8: u32,
    /// Length of current range in UTF-8 bytes
    range_len_utf8: u32,
    /// UTF-16 offset of start of range.
    /// To convert offset within this range:
    /// `utf16_offset = utf8_offset - range_start_utf8 + range_start_utf16`.
    /// We store UTF-16 range start, rather than `utf16_difference`, because it makes
    /// [`Self::convert_offset`] more efficient - 1 less instruction, and 1 less register.
    /// <https://godbolt.org/z/bPvzfE9Wf>
    range_start_utf16: u32,
    /// Index of current `Translation`
    index: u32,
    /// `Some` if this converter copies strings into the arena
    str_copier: Option<StrCopier<'a>>,
    /// Previous UTF-8 offset which [`Utf8ToUtf16Converter::convert_offset`] was called with.
    /// Only used in conformance tests.
    #[cfg(feature = "conformance")]
    previous_offset_utf8: u32,
    /// `true` if offsets will be converted in ascending order.
    /// Only used in conformance tests.
    #[cfg(feature = "conformance")]
    ascending_order: bool,
}

/// Copier of strings into the arena, for raw transfer.
///
/// Raw transfer's JS-side deserializer slices strings which are in the source text
/// from a Latin-1 copy of the source text, which is only correct for strings which are all ASCII.
/// So a converter with a [`StrCopier`] copies each string in the AST which is in the source text,
/// and contains non-ASCII characters, into the arena, and points the AST at the copy.
/// Afterwards, every string in the source text is ASCII.
///
/// A converter can tell if a string contains non-ASCII characters from its translation table,
/// without reading the string's bytes.
#[derive(Clone, Copy)]
pub(super) struct StrCopier<'a> {
    /// Allocator to copy strings into.
    pub allocator: &'a Allocator,
    /// Address of UTF-8 offset 0.
    /// Start of source text, minus the length of any prefix which was trimmed off it.
    pub source_start_addr: usize,
    /// UTF-8 offset of end of source text.
    pub source_end_offset: usize,
}

impl<'t, 'a> Utf8ToUtf16Converter<'t, 'a> {
    /// Create new [`Utf8ToUtf16Converter`].
    ///
    /// # SAFETY
    /// `translations` must contain at least 2 entries.
    #[cfg_attr(not(feature = "conformance"), expect(unused_variables))]
    pub(super) unsafe fn new(
        translations: &'t [Translation],
        ascending_order: bool,
        str_copier: Option<StrCopier<'a>>,
    ) -> Self {
        debug_assert!(translations.len() >= 2);

        // SAFETY: Caller guarantees `translations` contains at least 2 entries
        let range_len_utf8 = unsafe { translations.get_unchecked(1) }.utf8_offset;

        Self {
            translations,
            range_start_utf8: 0,
            range_start_utf16: 0,
            range_len_utf8,
            index: 0,
            str_copier,
            #[cfg(feature = "conformance")]
            previous_offset_utf8: 0,
            #[cfg(feature = "conformance")]
            ascending_order,
        }
    }

    /// Reset this [`Utf8ToUtf16Converter`] to starting position.
    ///
    /// After this call, it's ready to convert an ascending sequence of offsets in most efficient way.
    pub fn reset(&mut self) {
        self.range_start_utf8 = 0;
        self.range_start_utf16 = 0;
        // SAFETY: Caller guaranteed `translations` contains at least 2 entries in `new`
        self.range_len_utf8 = unsafe { self.translations.get_unchecked(1) }.utf8_offset;
        self.index = 0;

        #[cfg(feature = "conformance")]
        {
            self.previous_offset_utf8 = 0;
        }
    }

    /// Convert UTF-8 offset to UTF-16.
    ///
    /// Conversion is faster if `convert_offset` is called with offsets in ascending order.
    ///
    /// # Panics
    /// Panics if `offset` is less than previous offset `convert_offset` was called with,
    /// `conformance` Cargo features is enabled, and `Utf8ToUtf16Converter` was created with
    /// `ascending_order: true`.
    //
    // This method is optimized for the offset being within the current range.
    // This will be the case if `convert_offset` is called with offsets in ascending order,
    // and Unicode characters are fairly rare within the source.
    //
    // This method is written to reduce this common path to as few instructions as possible.
    // It's only 8 instructions on x86_64, with 2 branches, and using only 1 register.
    // https://godbolt.org/z/hz5xWGfYn
    //
    // `#[inline(always)]` because this function is small and on a very hot path.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub fn convert_offset(&mut self, offset: &mut u32) {
        let utf8_offset = *offset;

        #[cfg(feature = "conformance")]
        if self.ascending_order {
            assert!(utf8_offset >= self.previous_offset_utf8);
            self.previous_offset_utf8 = utf8_offset;
        }

        // When AST has been modified, it may contain unspanned AST nodes.
        // Offset 0 always translates to 0.
        // Don't allow this to fall into the slow path, and don't update the current range,
        // because nodes following this will likely be within same range as the last non-generated node.
        if utf8_offset == 0 {
            return;
        }

        let bytes_from_start_of_range = utf8_offset.wrapping_sub(self.range_start_utf8);
        if bytes_from_start_of_range < self.range_len_utf8 {
            // Offset is within current range
            *offset = self.range_start_utf16 + bytes_from_start_of_range;
        } else {
            // Offset is outside current range - slow path
            self.convert_offset_slow(offset);
        }
    }

    /// Convert UTF-8 offset to UTF-16 where offset is outside of current range
    /// (either before it, or after it).
    ///
    /// We have 1 method for both cases, and branch here on before/after to keep `convert_offset`
    /// as streamlined as possible.
    #[cold]
    #[inline(never)]
    #[expect(clippy::cast_possible_truncation)]
    fn convert_offset_slow(&mut self, offset: &mut u32) {
        // Find the range containing this offset
        let utf8_offset = *offset;
        let (next_index, range_end_utf8) = if utf8_offset < self.range_start_utf8 {
            #[cfg(feature = "conformance")]
            {
                assert!(!self.ascending_order);
            }

            self.find_range_before(utf8_offset)
        } else {
            self.find_range_after(utf8_offset)
        };

        // `find_range_before` and `find_range_after` always return a `next_index` which is > 0,
        // so `next_index - 1` cannot wrap around
        let index = next_index - 1;

        // SAFETY: `find_range_before` and `find_range_after` always return a `next_index` which is
        // `<= translations.len()`. So `next_index - 1` is in bounds.
        let translation = unsafe { *self.translations.get_unchecked(index) };
        let range_start_utf8 = translation.utf8_offset;
        let utf16_difference = translation.utf16_difference;

        self.index = index as u32;
        self.range_start_utf8 = range_start_utf8;
        self.range_len_utf8 = range_end_utf8 - range_start_utf8;
        self.range_start_utf16 = range_start_utf8 - utf16_difference;

        *offset = utf8_offset - utf16_difference;
    }

    /// Find range containing `utf8_offset` which is before current range.
    ///
    /// Returns index of range *after* the range containing the offset,
    /// and UTF-8 offset of start of that next range.
    /// i.e. the range containing the offset has index 1 less than the index that's returned by this method.
    ///
    /// The index returned is always `> 0` and `<= self.translations.len()`.
    fn find_range_before(
        &self,
        utf8_offset: u32,
    ) -> (
        usize, // index of next range
        u32,   // UTF-8 offset of start of next range
    ) {
        // TODO: Do linear search here before resorting to binary search.
        // I (@overlookmotel) have left that out for now, because when processing an AST straight
        // from the parser, it has offsets in ascending order, so this method won't be called anyway
        // for AST spans. It may still be called when processing module record, which may be out of order,
        // but module record has few entries, so is not critical for performance.

        // Find the first entry in table *after* the UTF-8 offset. This is the end of the new range.
        // Only need to search before current range, as we already know current range starts after `utf8_offset`.
        // SAFETY: `index` is always in bounds of `translations`.
        let search_ranges = unsafe { self.translations.get_unchecked(..self.index as usize) };
        let next_index =
            search_ranges.partition_point(|translation| utf8_offset >= translation.utf8_offset);

        // SAFETY: We only searched up to `self.index`, which is less than `translations.len()`.
        // So `next_index` is guaranteed to be in bounds.
        let range_end_utf8 = unsafe { self.translations.get_unchecked(next_index) }.utf8_offset;

        // First entry in table is `0, 0`. `partition_point` finds the first entry where
        // `utf8_offset < translation.utf8_offset` (or `translations.len()` if none exists).
        // So guaranteed `next_index > 0`, and `next_index <= translations.len()`.
        (next_index, range_end_utf8)
    }

    /// Find range containing `utf8_offset` which is after current range.
    ///
    /// Returns index of range *after* the range containing the offset,
    /// and UTF-8 offset of start of that next range.
    /// i.e. the range containing the offset has index 1 less than the index that's returned by this method.
    ///
    /// The index returned is always `> 0` and `<= self.translations.len()`.
    fn find_range_after(
        &self,
        utf8_offset: u32,
    ) -> (
        usize, // index of next range
        u32,   // UTF-8 offset of start of next range
    ) {
        // Find the first entry in table *after* the UTF-8 offset. This is the end of the new range.

        // Try linear search first.
        const LINEAR_SEARCH_ITERATIONS: usize = 8;

        // `utf8_offset` is after current range, so there must be another range after this one.
        // We don't need to include next range in search because we know it starts on or before `utf8_offset`,
        // and we're looking for a range which starts *after* `utf8_offset`.
        //
        // Note: `translations` is a slice, which has max length of `isize::MAX` on all platforms.
        // `self.index` is always in bounds of `translations`. So additions here cannot overflow `usize`.
        let mut next_index = self.index as usize + 2;
        let linear_search_end_index =
            min(next_index + LINEAR_SEARCH_ITERATIONS, self.translations.len());
        while next_index < linear_search_end_index {
            // SAFETY: `linear_search_end_index` is capped at `translations.len()`,
            // so `next_index` is in bounds
            let translation = unsafe { self.translations.get_unchecked(next_index) };
            if utf8_offset < translation.utf8_offset {
                return (next_index, translation.utf8_offset);
            }
            next_index += 1;
        }

        // If linear search exhausted all ranges, without finding a range which starts after `utf8_offset`,
        // then offset is in the last range. Return `u32::MAX` as the range end.
        if next_index == self.translations.len() {
            return (next_index, u32::MAX);
        }

        // Binary search over remaining translations.
        // SAFETY: `next_index < self.translations.len()`.
        let search_ranges = unsafe { self.translations.get_unchecked(next_index..) };
        next_index +=
            search_ranges.partition_point(|translation| utf8_offset >= translation.utf8_offset);

        let range_end_utf8 = if next_index < self.translations.len() {
            self.translations[next_index].utf8_offset
        } else {
            // `utf8_offset` is in last range. Return `u32::MAX` as the range end.
            u32::MAX
        };

        // We started search at a non-zero index, so `next_index` cannot be 0.
        // `next_index <= translations.len()`.
        (next_index, range_end_utf8)
    }

    /// Convert all spans in AST to UTF-16.
    ///
    /// If this converter was created by [`Utf8ToUtf16::raw_transfer_converter`],
    /// also copies strings in source text which contain non-ASCII characters into the arena.
    ///
    /// [`Utf8ToUtf16::raw_transfer_converter`]: super::Utf8ToUtf16::raw_transfer_converter
    #[inline] // Because it just delegates
    pub fn convert_program(&mut self, program: &mut Program<'a>) {
        self.visit_program(program);
    }

    /// Convert [`Span`] from UTF-8 offsets to UTF-16 offsets.
    pub fn convert_span(&mut self, span: &mut Span) {
        self.convert_offset(&mut span.start);
        self.convert_offset(&mut span.end);
    }

    /// Returns `true` if this converter copies strings into the arena (see [`StrCopier`]).
    #[inline]
    pub(crate) fn copies_strs(&self) -> bool {
        self.str_copier.is_some()
    }

    /// Copy [`Ident`] into the arena, if this converter copies strings (see [`StrCopier`]),
    /// and `ident` is in source text and contains non-ASCII characters.
    #[inline]
    pub(crate) fn convert_ident(&self, ident: &mut Ident<'a>) {
        self.copy_str_if_non_ascii(ident.as_str().as_bytes(), ident);
    }

    /// Copy [`Str`] into the arena, if this converter copies strings (see [`StrCopier`]),
    /// and `s` is in source text and contains non-ASCII characters.
    #[inline]
    pub(crate) fn convert_str(&self, s: &mut Str<'a>) {
        self.copy_str_if_non_ascii(s.as_str().as_bytes(), s);
    }

    /// Copy [`JSStr`] into the arena, if this converter copies strings (see [`StrCopier`]),
    /// and `s` is in source text and contains non-ASCII characters.
    #[inline]
    pub(crate) fn convert_js_str(&self, s: &mut JSStr<'a>) {
        self.copy_str_if_non_ascii(s.as_bytes(), s);
    }

    /// Copy string `s` into the arena, if this converter copies strings (see [`StrCopier`]),
    /// and `s` is in source text and contains non-ASCII characters.
    ///
    /// `bytes` are the bytes of `s`. They're a separate parameter because [`Ident`], [`Str`]
    /// and [`JSStr`] have no common trait which provides their bytes.
    ///
    /// The string must be converted while the current range contains its start.
    /// Callers convert a node's strings after converting its `start` offset,
    /// and before converting any later offset.
    /// Every string starts at its node's `start`, or after only ASCII characters (e.g. a quote).
    //
    // `#[inline(always)]` because this function is small and on a hot path
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn copy_str_if_non_ascii<S: CloneIn<'a, Cloned = S>>(&self, bytes: &[u8], s: &mut S) {
        let Some(str_copier) = &self.str_copier else { return };

        // Strings in the arena are before source text, so `start` wraps around to a large number
        let start = bytes.as_ptr().addr().wrapping_sub(str_copier.source_start_addr);
        if start >= str_copier.source_end_offset {
            return;
        }

        // An empty string contains no non-ASCII characters.
        // Empty strings may not be at their node's position. Parser creates empty strings
        // at start of source text, so the current range may not contain them.
        if bytes.is_empty() {
            return;
        }

        // `start` is in source text, and a string which starts in source text ends in source text.
        // UTF-8 offsets in source text are less than `u32::MAX`, because length of source text
        // is bounded by `MAX_LEN` (defined in `oxc_parser`). So `start` and `end` cannot truncate.
        #[expect(clippy::cast_possible_truncation)]
        let (start, end) = (start as u32, (start + bytes.len()) as u32);

        debug_assert!(
            start.wrapping_sub(self.range_start_utf8) < self.range_len_utf8,
            "String at UTF-8 offset {start} is not in current range"
        );

        // Current range starts at end of a non-ASCII character, and ends at end of the next one.
        // A string which starts in it, and ends before its end, contains no non-ASCII characters.
        // A string which starts in it, but doesn't end before its end, contains the non-ASCII
        // character which ends at end of the range.
        //
        // Checking `start` as well as `end` means that, if the string doesn't start in current
        // range, the result is still correct, but an ASCII string may be copied unnecessarily.
        if start >= self.range_start_utf8 && end - self.range_start_utf8 < self.range_len_utf8 {
            return;
        }

        *s = s.clone_in(str_copier.allocator);
    }

    /// Convert a single UTF-16 offset back to UTF-8.
    ///
    /// Note: This method is not optimized. It always performs a binary search.
    /// It's only intended for use in linter, where it will be called infrequently.
    pub fn convert_offset_back(&self, offset: &mut u32) {
        // Find first translation whose UTF-16 offset is after `utf16_offset`
        let utf16_offset = *offset;
        let next_index = self.translations.partition_point(|translation| {
            utf16_offset >= translation.utf8_offset - translation.utf16_difference
        });

        // First entry in table is `0, 0`. `partition_point` finds the first entry where
        // `utf16_offset < translation.utf8_offset - translation.utf16_difference`
        // (or `translations.len()` if none exists).
        // So guaranteed `next_index > 0`, and `next_index <= translations.len()`.
        let index = next_index - 1;

        // SAFETY: `next_index <= translations.len()`, so `next_index - 1` is in bounds
        let translation = unsafe { self.translations.get_unchecked(index) };

        *offset += translation.utf16_difference;
    }

    /// Convert [`Span`] from UTF-16 offsets to UTF-8 offsets.
    pub fn convert_span_back(&self, span: &mut Span) {
        self.convert_offset_back(&mut span.start);
        self.convert_offset_back(&mut span.end);
    }
}

impl<'a> VisitMutModuleRecord<'a> for Utf8ToUtf16Converter<'_, 'a> {
    fn visit_name_span(&mut self, name_span: &mut NameSpan<'a>) {
        // Convert `name` in between converting `start` and `end` of `span`,
        // so current range contains start of `name` (see `copy_str_if_non_ascii`)
        self.convert_offset(&mut name_span.span.start);
        self.convert_str(&mut name_span.name);
        self.convert_offset(&mut name_span.span.end);
    }

    fn visit_span(&mut self, span: &mut Span) {
        self.convert_span(span);
    }
}
