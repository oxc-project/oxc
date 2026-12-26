use oxc_ast::ast::Program;
use oxc_data_structures::non_ascii_index::{NonAsciiIndex, RangeState};
use oxc_span::Span;
use oxc_syntax::module_record::VisitMutModuleRecord;

use crate::VisitMut;

/// Offset converter, optimized for converting a sequence of offsets in ascending order.
///
/// ## Implementation details
///
/// At any time, one range of the source text is active.
/// This range starts at byte `range_start_utf8`, and is `range_len_utf8` bytes long.
/// All offsets within the range differ from their UTF-16 offsets by the same amount (the shift).
/// A UTF-8 offset within this range can be converted to UTF-16 offset with the formula
/// `utf16_offset = utf8_offset - range_start_utf8 + range_start_utf16`.
///
/// [`convert_offset`] has a very fast path for converting offsets in the current range.
///
/// If the offset is outside current range (either before it, or after it), the range containing that
/// offset is identified via [`NonAsciiIndex`], and becomes the new current range.
///
/// Therefore, when converting a sequence of offsets in ascending order, the vast majority of
/// conversions will hit the fast path, as they'll be within the same range as the last offset.
/// When an offset is outside current range, there's a cost (`convert_offset_slow`),
/// but then the stretch of source text containing that offset becomes the current range,
/// and the next run of offsets which are before the end of that range will all hit the fast path again.
///
/// [`convert_offset`]: Self::convert_offset
pub struct Utf8ToUtf16Converter<'t> {
    /// Index of non-ASCII characters in the source text
    index: &'t NonAsciiIndex,
    /// Current range, as a position within `index`
    range: RangeState,
    /// UTF-8 offset of start of current range
    range_start_utf8: u32,
    /// Length of current range in UTF-8 bytes
    range_len_utf8: u32,
    /// UTF-16 offset of start of range.
    /// To convert offset within this range:
    /// `utf16_offset = utf8_offset - range_start_utf8 + range_start_utf16`.
    /// We store UTF-16 range start, rather than the shift, because it makes
    /// [`Self::convert_offset`] more efficient - 1 less instruction, and 1 less register.
    /// <https://godbolt.org/z/bPvzfE9Wf>
    range_start_utf16: u32,
    /// Previous UTF-8 offset which [`Utf8ToUtf16Converter::convert_offset`] was called with.
    /// Only used in conformance tests.
    #[cfg(feature = "conformance")]
    previous_offset_utf8: u32,
    /// `true` if offsets will be converted in ascending order.
    /// Only used in conformance tests.
    #[cfg(feature = "conformance")]
    ascending_order: bool,
}

impl<'t> Utf8ToUtf16Converter<'t> {
    /// Create new [`Utf8ToUtf16Converter`].
    #[cfg_attr(not(feature = "conformance"), expect(unused_variables))]
    pub(super) fn new(index: &'t NonAsciiIndex, ascending_order: bool) -> Self {
        let mut converter = Self {
            index,
            range: index.first_range(),
            range_start_utf8: 0,
            range_start_utf16: 0,
            range_len_utf8: 0,
            #[cfg(feature = "conformance")]
            previous_offset_utf8: 0,
            #[cfg(feature = "conformance")]
            ascending_order,
        };
        converter.sync_range();
        converter
    }

    /// Reset this [`Utf8ToUtf16Converter`] to starting position.
    ///
    /// After this call, it's ready to convert an ascending sequence of offsets in most efficient way.
    pub fn reset(&mut self) {
        self.index.seek_range(&mut self.range, 0);
        self.sync_range();

        #[cfg(feature = "conformance")]
        {
            self.previous_offset_utf8 = 0;
        }
    }

    /// Copy current range of `self.range` into the fields used by the fast path. Returns the
    /// range's shift. Subtract it from a UTF-8 offset in the range to get the UTF-16 offset.
    #[inline]
    fn sync_range(&mut self) -> u32 {
        let (start, end, shift) = (self.range.start(), self.range.end(), self.range.shift());
        self.range_start_utf8 = start;
        self.range_len_utf8 = end - start;
        self.range_start_utf16 = start - shift;
        shift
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
    fn convert_offset_slow(&mut self, offset: &mut u32) {
        #[cfg(feature = "conformance")]
        if self.ascending_order {
            assert!(*offset >= self.range_start_utf8);
        }

        let utf8_offset = *offset;
        if utf8_offset < self.range_start_utf8 {
            self.index.seek_range(&mut self.range, utf8_offset);
        } else {
            // Offset is after current range.
            self.index.seek_range_forward(&mut self.range, utf8_offset);
        }
        let shift = self.sync_range();
        *offset = utf8_offset - shift;
    }

    /// Convert all spans in AST to UTF-16.
    #[inline] // Because it just delegates
    pub fn convert_program(&mut self, program: &mut Program<'_>) {
        self.visit_program(program);
    }

    /// Convert [`Span`] from UTF-8 offsets to UTF-16 offsets.
    pub fn convert_span(&mut self, span: &mut Span) {
        self.convert_offset(&mut span.start);
        self.convert_offset(&mut span.end);
    }

    /// Convert a single UTF-16 offset back to UTF-8.
    ///
    /// Note: This method is not optimized. It always performs a binary search.
    /// It's only intended for use in linter, where it will be called infrequently.
    pub fn convert_offset_back(&self, offset: &mut u32) {
        *offset = self.index.utf8_offset(*offset);
    }

    /// Convert [`Span`] from UTF-16 offsets to UTF-8 offsets.
    pub fn convert_span_back(&self, span: &mut Span) {
        self.convert_offset_back(&mut span.start);
        self.convert_offset_back(&mut span.end);
    }
}

impl VisitMutModuleRecord for Utf8ToUtf16Converter<'_> {
    fn visit_span(&mut self, span: &mut Span) {
        self.convert_span(span);
    }
}
