//! [`Source`] - holds source to be parsed, stored in an arena with padding after it.

use std::{
    alloc::Layout,
    ptr::NonNull,
    slice,
    str::{self, Utf8Error},
};

use simdutf8::basic;

use oxc_allocator::Allocator;
use oxc_data_structures::assert_unchecked;
use oxc_span::SourceType;

mod reader;
mod valid_source;
pub use reader::SourceFileError;
pub use valid_source::ValidSource;

#[cfg(test)]
mod tests;

/// Source to be parsed.
///
/// A `Source` holds:
///
/// - The source bytes.
/// - The [`SourceType`] of the code.
/// - The [`Allocator`] which the source bytes are stored in.
///
/// The source bytes are always stored in the [`Allocator`]'s arena,
/// followed by [`PADDING`] zero bytes.
/// The bytes before them, back to the previous multiple of [`ALIGNMENT`], are always readable too.
///
/// # Creating a `Source`
///
/// - [`from_str`] copies a `&str` into the arena.
/// - [`from_strs`] copies several `&str`s into the arena, concatenated together.
/// - [`from_bytes`] copies a `&[u8]` into the arena.
/// - [`read_from_file`] reads a file directly into the arena, without copying it again.
///   Source type is inferred from the file extension.
/// - [`read_from_file_with_source_type`] is the same as [`read_from_file`] but with
///   the specified source type. Must be used instead of [`read_from_file`] for files
///   with non-standard file extensions (e.g. `.vue`, `.svelte`, `.astro`).
/// - [`read_from_reader`] reads from a reader (e.g. stdin) directly into the arena.
///
/// `Source` does not check that the source bytes are valid UTF-8.
///
/// # Parsing
///
/// - [`parse`] parses the whole source. There are variants of it which take
///   [`ParseOptions`] and a [`ParserConfig`].
/// - [`parse_expression`] parses the whole source as a single expression.
/// - [`parse_section`] parses a section of the source, for files which contain JS/TS code
///   embedded in something else (e.g. `.vue`, `.svelte`, `.astro`).
///
/// # Example
///
/// ```
/// use oxc_allocator::Allocator;
/// use oxc_parser::Source;
/// use oxc_span::SourceType;
///
/// let allocator = Allocator::default();
/// let source = Source::from_str("let x = 1;", SourceType::mjs(), &allocator);
/// assert_eq!(source.as_bytes(), b"let x = 1;");
/// ```
///
/// [`PADDING`]: Self::PADDING
/// [`ALIGNMENT`]: Self::ALIGNMENT
/// [`from_str`]: Self::from_str
/// [`from_strs`]: Self::from_strs
/// [`from_bytes`]: Self::from_bytes
/// [`from_raw_parts`]: Self::from_raw_parts
/// [`read_from_file`]: Self::read_from_file
/// [`read_from_file_with_source_type`]: Self::read_from_file_with_source_type
/// [`read_from_reader`]: Self::read_from_reader
/// [`parse`]: Self::parse
/// [`parse_expression`]: Self::parse_expression
/// [`parse_section`]: Self::parse_section
/// [`ParseOptions`]: crate::ParseOptions
/// [`ParserConfig`]: crate::config::ParserConfig
//
// # Invariants
//
// 1. `ptr` points to a region of memory `len + PADDING` bytes long, within `allocator`'s arena.
// 2. `ptr` is valid for reading and writing all of that region, for the whole of `'a`.
// 3. The first `len` bytes of the region are initialized.
// 4. The `PADDING` bytes after them are zero.
// 5. No reference to any byte of the region at offset `sections_end` or later exists,
//    except ones which borrow this `Source`.
// 6. Bytes of the region before offset `sections_end` may be referenced for the whole of `'a`
//    (by ASTs of sections which have been parsed). Nothing writes to them.
// 7. `sections_end <= len`.
// 8. If `is_valid_utf8` is `true`, the first `len` bytes are valid UTF-8.
// 9. The bytes from `ptr` rounded down to a multiple of `ALIGNMENT`, up to `ptr`,
//    are initialized, and within the same allocation as the region.
//    `ptr` is valid for reading them for the whole of `'a`. Nothing writes to them during `'a`.
//    If `ptr` is aligned on `ALIGNMENT`, there are no such bytes.
//
// `Source` is not `Clone` or `Copy`. A 2nd copy would be a way to break invariant (5).
pub struct Source<'a> {
    /// Pointer to start of source bytes.
    ptr: NonNull<u8>,
    /// Length of source in bytes, not including padding.
    len: usize,
    /// Offset of end of the last section parsed with `Source::parse_section`.
    /// 0 if no section has been parsed.
    sections_end: usize,
    /// `true` if source bytes are known to be valid UTF-8.
    is_valid_utf8: bool,
    /// Source type to parse source as.
    #[expect(clippy::struct_field_names)]
    source_type: SourceType,
    /// Allocator which source bytes are stored in.
    allocator: &'a Allocator,
}

impl<'a> Source<'a> {
    /// Number of zero bytes which follow the source bytes.
    ///
    /// The lexer reads into the padding instead of checking for the end of the source before
    /// each read, and uses the first zero byte of it as a sentinel for end of file.
    pub const PADDING: usize = 64;

    /// Alignment which readable memory before the source bytes extends back to.
    ///
    /// The source bytes do not necessarily start at a multiple of `ALIGNMENT`. If they don't,
    /// the bytes before them, back to the previous multiple of `ALIGNMENT`, are readable too.
    /// For example, if the source bytes start at address 200, the bytes at addresses 192 to 199
    /// are readable.
    ///
    /// "Readable" means the bytes are initialized, are in the same allocation as the source bytes,
    /// and can be read via the pointer to the source bytes.
    ///
    /// Together with the [`PADDING`] after the source bytes, this means the source can be read
    /// in blocks of `ALIGNMENT` bytes, each starting at a multiple of `ALIGNMENT`.
    ///
    /// All constructors except [`from_raw_parts`] start the source bytes at a multiple of
    /// `ALIGNMENT`, so there are no bytes before them which need to be readable.
    /// [`from_raw_parts`] requires its caller to ensure they're readable.
    ///
    /// [`PADDING`]: Self::PADDING
    /// [`from_raw_parts`]: Self::from_raw_parts
    pub const ALIGNMENT: usize = 64;

    /// Create a [`Source`] from a `&str`.
    ///
    /// `source_text` is copied into `allocator`.
    ///
    /// # Panics
    ///
    /// Panics if `source_text.len()` + [`PADDING`], rounded up to a multiple of [`ALIGNMENT`],
    /// exceeds `isize::MAX`.
    ///
    /// [`PADDING`]: Self::PADDING
    /// [`ALIGNMENT`]: Self::ALIGNMENT
    pub fn from_str(source_text: &str, source_type: SourceType, allocator: &'a Allocator) -> Self {
        // SAFETY: A `&str` is valid UTF-8
        let source =
            unsafe { Self::copy_from(source_text.as_bytes(), true, source_type, allocator) };
        source.expect("Source text is too long")
    }

    /// Create a [`Source`] from an array of `&str`s, concatenated together.
    ///
    /// The strings are copied into `allocator` one after another, to form a single source.
    /// This copies each string once. Concatenating them into a string first,
    /// and passing that to [`from_str`], would copy them twice.
    ///
    /// # Example
    ///
    /// ```
    /// use oxc_allocator::Allocator;
    /// use oxc_parser::Source;
    /// use oxc_span::SourceType;
    ///
    /// let allocator = Allocator::default();
    /// let source = Source::from_strs(["(", "{ x: 1 }", ")"], SourceType::mjs(), &allocator);
    /// assert_eq!(source.as_bytes(), b"({ x: 1 })");
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if total length of the strings + [`PADDING`], rounded up to a multiple of
    /// [`ALIGNMENT`], exceeds `isize::MAX`.
    ///
    /// [`from_str`]: Self::from_str
    /// [`PADDING`]: Self::PADDING
    /// [`ALIGNMENT`]: Self::ALIGNMENT
    //
    // `#[inline(always)]` because want compiler to be able to remove the overflow checks
    // where some of `strs` are statically known
    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub fn from_strs<const N: usize>(
        strs: [&str; N],
        source_type: SourceType,
        allocator: &'a Allocator,
    ) -> Self {
        // Calculate total length of all the strings concatenated.
        //
        // We have to use `checked_add` here to guard against additions wrapping around
        // if some of the input `&str`s are very long, or there's many of them.
        //
        // However, `&str`s have max length of `isize::MAX`.
        // https://users.rust-lang.org/t/does-str-reliably-have-length-isize-max/126777
        // Use `assert_unchecked!` to communicate this invariant to compiler, which allows it to
        // remove the overflow checks where some of `strs` are static, so their length is known.
        //
        // e.g. `Source::from_strs(["(", text, "\n)"], ..)` requires no checks at all on the
        // additions, because the static parts have total length of 3 bytes, and `text` has
        // max length of `isize::MAX`. `isize::MAX as usize + 3` cannot overflow `usize`.
        //
        // `StringBuilder::from_strs_array_in` in `oxc_allocator` does the same.
        #[expect(clippy::checked_conversions)]
        let len = strs.iter().try_fold(0usize, |len, s| {
            let str_len = s.len();
            // SAFETY: `&str`s have maximum length of `isize::MAX`
            unsafe { assert_unchecked!(str_len <= (isize::MAX as usize)) };
            len.checked_add(str_len)
        });

        // Check the strings plus padding are not too large for an allocation
        let len = len.filter(|&len| padded_layout(len).is_some());
        let len = len.expect("Source text is too long");

        // Create the `Source` in a separate function, to ensure that `from_strs` is inlined,
        // so that compiler has knowledge to remove the overflow checks above.
        // Compiler can choose whether or not to inline `from_strs_with_len`.
        // SAFETY: `len` is the total length of `strs`, which was calculated correctly above.
        // `padded_layout(len)` returned `Some`.
        unsafe { Self::from_strs_with_len(strs, len, source_type, allocator) }
    }

    /// Create a [`Source`] from an array of `&str`s, concatenated together,
    /// with their total length provided.
    ///
    /// The strings are copied into `allocator`.
    ///
    /// # SAFETY
    ///
    /// - `len` must be the total length of all the strings in `strs`.
    /// - `padded_layout(len)` must return `Some`.
    unsafe fn from_strs_with_len<const N: usize>(
        strs: [&str; N],
        len: usize,
        source_type: SourceType,
        allocator: &'a Allocator,
    ) -> Self {
        // SAFETY: Caller guarantees `padded_layout(len)` returns `Some`
        let layout = unsafe { padded_layout(len).unwrap_unchecked() };
        let ptr = allocator.alloc_layout(layout);

        let mut dest_ptr = ptr;
        for s in strs {
            let src_ptr = NonNull::from(s.as_bytes()).cast::<u8>();
            // SAFETY: `ptr` points to a new allocation of `len + PADDING` bytes, and `len` is
            // the total length of the strings. `dest_ptr` is `ptr` plus the lengths of the strings
            // before this one. So `dest_ptr` is valid for writing `s.len()` bytes, and the pointer
            // after them is in bounds of the allocation. A new allocation cannot overlap `s`.
            unsafe {
                dest_ptr.copy_from_nonoverlapping(src_ptr, s.len());
                dest_ptr = dest_ptr.add(s.len());
            }
        }

        debug_assert_eq!(dest_ptr.addr().get() - ptr.addr().get(), len);

        // SAFETY:
        // - `ptr` points to a new allocation of `len + PADDING` bytes in `allocator`'s arena.
        //   Nothing else has a pointer or reference to it.
        // - The first `len` bytes were initialized just above.
        // - Each of the strings is valid UTF-8, and a concatenation of valid UTF-8 strings
        //   is valid UTF-8.
        // - `padded_layout` aligns the allocation on `ALIGNMENT`, so there are no bytes before `ptr`
        //   which must be readable.
        unsafe { Self::from_raw_parts(ptr, len, true, source_type, allocator) }
    }

    /// Create a [`Source`] from a `&[u8]`.
    ///
    /// `source_bytes` is copied into `allocator`. It does not need to be valid UTF-8.
    ///
    /// # Panics
    ///
    /// Panics if `source_bytes.len()` + [`PADDING`], rounded up to a multiple of [`ALIGNMENT`],
    /// exceeds `isize::MAX`.
    ///
    /// [`PADDING`]: Self::PADDING
    /// [`ALIGNMENT`]: Self::ALIGNMENT
    pub fn from_bytes(
        source_bytes: &[u8],
        source_type: SourceType,
        allocator: &'a Allocator,
    ) -> Self {
        // SAFETY: `is_valid_utf8` is `false`
        let source = unsafe { Self::copy_from(source_bytes, false, source_type, allocator) };
        source.expect("Source is too long")
    }

    /// Create a [`Source`] from source bytes which are already in `allocator`'s arena.
    ///
    /// The source bytes are the `len` bytes starting at `ptr`.
    /// This function writes [`PADDING`] zero bytes after them.
    ///
    /// # SAFETY
    ///
    /// - `ptr` must point to a region of memory `len` + [`PADDING`] bytes long,
    ///   within `allocator`'s arena.
    /// - `ptr` must be valid for reading and writing all of that region, for the whole of `'a`.
    /// - The first `len` bytes of the region must be initialized.
    /// - No reference to any part of the region may exist.
    /// - The region must not be read or written during `'a`, except via the returned `Source`,
    ///   or references obtained from it.
    /// - If `is_valid_utf8` is `true`, the first `len` bytes must be valid UTF-8.
    /// - The bytes from `ptr` rounded down to a multiple of [`ALIGNMENT`], up to `ptr`,
    ///   must be initialized, and within the same allocation as the region.
    ///   `ptr` must be valid for reading them for the whole of `'a`.
    ///   No mutable reference to them may exist, and they must not be written to, during `'a`.
    ///   If `ptr` is aligned on [`ALIGNMENT`], there are no such bytes, so this is always satisfied.
    ///
    /// [`PADDING`]: Self::PADDING
    /// [`ALIGNMENT`]: Self::ALIGNMENT
    pub unsafe fn from_raw_parts(
        ptr: NonNull<u8>,
        len: usize,
        is_valid_utf8: bool,
        source_type: SourceType,
        allocator: &'a Allocator,
    ) -> Self {
        // SAFETY: Caller guarantees `ptr` is valid for writing `len + PADDING` bytes,
        // and that no reference to the last `PADDING` bytes of them exists
        unsafe { ptr.add(len).write_bytes(0, Self::PADDING) };

        Self { ptr, len, sections_end: 0, is_valid_utf8, source_type, allocator }
    }

    /// Convert this [`Source`] into its raw parts.
    ///
    /// Returns the same values as [`from_raw_parts`] takes, in the same order:
    ///
    /// - Pointer to the start of the source bytes.
    /// - Length of the source in bytes, not including padding.
    /// - `true` if the source bytes are known to be valid UTF-8.
    /// - [`SourceType`] of the source.
    /// - [`Allocator`] which the source bytes are stored in.
    ///
    /// The source bytes remain in the [`Allocator`]. A `Source` borrows its [`Allocator`],
    /// so the two cannot be moved together (e.g. to another thread). The pointer, length
    /// and other values can be moved along with the [`Allocator`], and the [`Source`] recreated
    /// later with [`from_raw_parts`].
    ///
    /// # Read-only
    ///
    /// The pointer is valid for reading the source bytes for the whole of `'a`.
    ///
    /// It must be treated as read-only. Nothing may be written through it, or through any pointer
    /// derived from it. The only exception is passing it to [`from_raw_parts`] to recreate
    /// the [`Source`].
    ///
    /// Recreating the [`Source`] is subject to [`from_raw_parts`]'s safety requirements.
    /// In particular, if sections of this [`Source`] have been parsed, it cannot be recreated
    /// while any reference to their source text exists (e.g. in their ASTs).
    ///
    /// Code which created this [`Source`] may rely on the source bytes being unchanged
    /// (e.g. to recreate it later as known-valid UTF-8).
    ///
    /// [`from_raw_parts`]: Self::from_raw_parts
    #[inline]
    pub fn into_raw_parts(self) -> (NonNull<u8>, usize, bool, SourceType, &'a Allocator) {
        (self.ptr, self.len, self.is_valid_utf8, self.source_type, self.allocator)
    }

    /// Get [`SourceType`] which source will be parsed as.
    #[inline]
    pub fn source_type(&self) -> SourceType {
        self.source_type
    }

    /// Set [`SourceType`] which source will be parsed as.
    ///
    /// # Example
    ///
    /// ```
    /// use oxc_allocator::Allocator;
    /// use oxc_parser::Source;
    /// use oxc_span::SourceType;
    ///
    /// let allocator = Allocator::default();
    /// let mut source = Source::from_str("<div />", SourceType::mjs(), &allocator);
    ///
    /// // Enable JSX
    /// source.set_source_type(source.source_type().with_jsx(true));
    /// assert!(source.source_type().is_jsx());
    /// ```
    #[inline]
    pub fn set_source_type(&mut self, source_type: SourceType) {
        self.source_type = source_type;
    }

    /// Get [`Allocator`] which source bytes are stored in.
    #[inline]
    pub fn allocator(&self) -> &'a Allocator {
        self.allocator
    }

    /// Get length of source in bytes, not including padding.
    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if source is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Get source bytes, without padding.
    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        // SAFETY: `ptr` points to `len` initialized bytes.
        // They cannot be written to while `self` is borrowed.
        unsafe { slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    /// Get source as a `&str`.
    ///
    /// If source is not already known to be valid UTF-8, this validates it,
    /// which is a pass over the whole source.
    /// The result is recorded, so later calls do not validate again.
    ///
    /// # Errors
    ///
    /// Returns [`Utf8Error`] if source is not valid UTF-8.
    #[inline]
    pub fn as_str(&mut self) -> Result<&str, Utf8Error> {
        if !self.is_valid_utf8 {
            self.validate_utf8()?;
        }

        // SAFETY: Source bytes are valid UTF-8.
        // Either that was already known, or `validate_utf8` just checked it.
        Ok(unsafe { str::from_utf8_unchecked(self.as_bytes()) })
    }

    /// Consume this [`Source`], and get its source as a `&str` which lives as long as
    /// the [`Allocator`] does.
    ///
    /// If source is not already known to be valid UTF-8, this validates it,
    /// which is a pass over the whole source.
    ///
    /// Use this to get the whole source text after parsing sections of it with
    /// [`Source::parse_section`]. When the whole source is parsed with [`Source::parse`],
    /// [`Program::source_text`] is the source text.
    ///
    /// # Errors
    ///
    /// Returns [`Utf8Error`] if source is not valid UTF-8.
    ///
    /// [`Program::source_text`]: oxc_ast::ast::Program::source_text
    #[inline]
    pub fn into_str(mut self) -> Result<&'a str, Utf8Error> {
        if !self.is_valid_utf8 {
            self.validate_utf8()?;
        }

        // SAFETY: `ptr` points to `len` initialized bytes, which are valid for reads for `'a`.
        // This `Source` is consumed, so nothing can write to them after this.
        let bytes = unsafe { slice::from_raw_parts(self.ptr.as_ptr(), self.len) };

        // SAFETY: Source bytes are valid UTF-8.
        // Either that was already known, or `validate_utf8` just checked it.
        Ok(unsafe { str::from_utf8_unchecked(bytes) })
    }

    /// Check if this [`Source`] is empty, or contains only whitespace.
    ///
    /// Whitespace is what [`char::is_whitespace`] defines (Unicode `White_Space` property).
    /// So if source is valid UTF-8, this is equivalent to `source_text.trim().is_empty()`.
    ///
    /// Note that this is *not* the same set of characters as JavaScript treats as whitespace.
    ///
    /// Source does not need to be valid UTF-8, and this does not validate it.
    /// Each whitespace character is matched as its UTF-8 encoding,
    /// and any other byte means source is not all whitespace.
    ///
    /// If this returns `true`, source is valid UTF-8, and that is recorded,
    /// so [`as_str`] and [`into_str`] do not validate it again.
    ///
    /// [`as_str`]: Self::as_str
    /// [`into_str`]: Self::into_str
    pub fn is_all_whitespace(&mut self) -> bool {
        let mut bytes = self.as_bytes();

        loop {
            bytes = match bytes {
                [] => break,
                // U+0009 - U+000D, U+0020
                [b'\t'..=b'\r' | b' ', rest @ ..]
                // U+0085, U+00A0
                | [0xC2, 0x85 | 0xA0, rest @ ..]
                // U+1680
                | [0xE1, 0x9A, 0x80, rest @ ..]
                // U+2000 - U+200A, U+2028, U+2029, U+202F
                | [0xE2, 0x80, 0x80..=0x8A | 0xA8 | 0xA9 | 0xAF, rest @ ..]
                // U+205F
                | [0xE2, 0x81, 0x9F, rest @ ..]
                // U+3000
                | [0xE3, 0x80, 0x80, rest @ ..] => rest,
                _ => return false,
            };
        }

        // Source bytes consist only of UTF-8 encodings of whitespace characters,
        // so they are valid UTF-8. This upholds invariant (8).
        self.is_valid_utf8 = true;

        true
    }

    /// Run `parse` on a section of this [`Source`].
    ///
    /// The section is the bytes of the source from offset `start` up to (not including) `end`.
    /// `parse` receives the section as a [`Source`] of its own, with [`SourceType`] `source_type`.
    /// The section is not copied.
    ///
    /// A [`Source`] must be followed by [`Source::PADDING`] zero bytes, but what follows the section
    /// is the rest of the source. So the bytes following the section are saved, overwritten
    /// with zeros while `parse` runs, and written back once it returns (or panics).
    ///
    /// # Panics
    ///
    /// Panics if any of:
    ///
    /// - `start > end`.
    /// - `end > self.len()`.
    /// - `start` is before the end of a section which was passed to this method previously.
    ///
    /// # SAFETY
    ///
    /// Once `parse` returns, neither the [`Source`] passed to it, nor anything created from it
    /// which can read its padding (a `Lexer`, and its `SourcePosition`s), may exist.
    /// References to the section's source text may. They are valid for `'a`.
    pub(crate) unsafe fn with_section<R>(
        &mut self,
        source_type: SourceType,
        start: usize,
        end: usize,
        parse: impl FnOnce(Source<'a>) -> R,
    ) -> R {
        /// Guard which writes back the bytes which followed a section, when it's dropped.
        struct Restore {
            /// Pointer to the `PADDING` bytes after the section.
            ptr: NonNull<[u8; Source::PADDING]>,
            /// The bytes to write back.
            bytes: [u8; Source::PADDING],
        }

        impl Drop for Restore {
            fn drop(&mut self) {
                // SAFETY: Same as for the write of zeros in `with_section`.
                // `with_section`'s caller guarantees nothing which reads the padding exists now.
                unsafe { self.ptr.write(self.bytes) };
            }
        }

        assert!(start <= end && end <= self.len, "Section is out of bounds");
        assert!(start >= self.sections_end, "Section overlaps a section which is already parsed");

        // Section's source bytes are only known to be valid UTF-8 if the whole source is,
        // and section starts and ends on character boundaries.
        // If not, `is_valid_utf8` is `false` for the section, so the parser checks it.
        let is_valid_utf8 = self.is_valid_utf8 && {
            // SAFETY: `start <= end <= self.len` (checked above), so both offsets are within
            // the first `len + 1` bytes of the region. The first `len` bytes are source bytes,
            // which are initialized. The byte after them is the 1st byte of the padding,
            // which is zero. So both reads are in bounds of the region, and of initialized bytes.
            let (start_byte, after_end_byte) =
                unsafe { (self.ptr.add(start).read(), self.ptr.add(end).read()) };

            // Source bytes are valid UTF-8, so an offset is on a character boundary unless the byte
            // at that offset is a continuation byte. That holds for offset `len` too,
            // where the byte read is the zero byte of padding.
            is_utf8_char_boundary(start_byte) && is_utf8_char_boundary(after_end_byte)
        };

        // `parse` can hand out references to the section's source bytes which live for `'a`,
        // so they must not be written to from now on. Record that, to uphold invariant (6).
        // Do it before calling `parse`, so it's recorded even if `parse` panics.
        self.sections_end = end;

        // The `PADDING` bytes after the section are the tail of the source which follows it,
        // and then, if the tail is shorter than `PADDING`, the start of the source's own padding,
        // which is already zero. Save all `PADDING` bytes, and overwrite them with zeros.
        // Saving bytes of the source's own padding is not necessary, but it makes the reads
        // and writes a fixed size.
        // SAFETY: `end <= self.len`, so `tail_ptr` is in bounds of the region
        let tail_ptr = unsafe { self.ptr.add(end) }.cast::<[u8; Source::PADDING]>();
        // SAFETY:
        // - `end <= self.len`, and the region is `self.len + PADDING` bytes long, so the `PADDING`
        //   bytes starting at `tail_ptr` are within the region, and valid for reads.
        // - They are initialized (they're source bytes, or padding).
        // - `[u8; PADDING]` has no alignment requirement.
        let _restore = Restore { ptr: tail_ptr, bytes: unsafe { tail_ptr.read() } };
        // SAFETY:
        // - The `PADDING` bytes starting at `tail_ptr` are within the region (see above),
        //   and valid for writes.
        // - `[u8; PADDING]` has no alignment requirement.
        // - They are at offset `end` or later, and `sections_end == end`, so no reference
        //   to them exists, except ones which borrow `self`. `self` is mutably borrowed here.
        unsafe { tail_ptr.write([0; Self::PADDING]) };

        // The section fulfils all the invariants of a `Source`:
        // - Its region is `end - start + PADDING` bytes, starting at offset `start`.
        //   `end <= self.len`, so that's within this `Source`'s region,
        //   and so is valid for reads and writes for `'a`.
        // - Its first `end - start` bytes are initialized.
        // - The `PADDING` bytes after them were just set to zero. Nothing writes to them until
        //   `_restore` is dropped. Caller guarantees the section `Source` does not exist then.
        // - `start` was at or after the previous value of `sections_end`,
        //   so no reference to any byte of the section's region exists.
        // - `is_valid_utf8` is only `true` if the section's source bytes are valid UTF-8.
        // - The bytes from the section's start rounded down to a multiple of `ALIGNMENT`, up to its
        //   start, are this `Source`'s source bytes before offset `start`, and/or bytes before this
        //   `Source`'s start which invariant (9) covers (rounding down `self.ptr + start` cannot
        //   go below `self.ptr` rounded down). Either way, they're initialized, within the same
        //   allocation, and readable via the section's pointer, which is derived from `self.ptr`.
        //   Source bytes before offset `start` are before `sections_end`, so invariant (6) ensures
        //   nothing writes to them during `'a`. Invariant (9) ensures nothing writes to the others.
        //
        // The section's `sections_end` is its length, so it cannot be split into sections itself.
        // Doing that would write to bytes of this `Source` which are before its `sections_end`,
        // and invariant (6) says nothing writes to those.
        // Probably this restriction is unnecessary, but better to be safe.
        //
        // SAFETY: `start <= self.len`, so `start` is in bounds of the region
        let ptr = unsafe { self.ptr.add(start) };
        let len = end - start;
        let section = Self {
            ptr,
            len,
            sections_end: len,
            is_valid_utf8,
            source_type,
            allocator: self.allocator,
        };

        parse(section)

        // `_restore` is dropped here, which writes back the bytes which followed the section
    }

    /// Check that source bytes are valid UTF-8, and record that they are.
    ///
    /// # Errors
    ///
    /// Returns [`Utf8Error`] if source bytes are not valid UTF-8.
    fn validate_utf8(&mut self) -> Result<(), Utf8Error> {
        let bytes = self.as_bytes();

        // `simdutf8` is faster than `str::from_utf8`, but its error doesn't say where
        // the invalid bytes are. If validation fails, validate again with `str::from_utf8`,
        // to get an error which does.
        if basic::from_utf8(bytes).is_err() {
            str::from_utf8(bytes)?;
        }

        self.is_valid_utf8 = true;
        Ok(())
    }

    /// Record that source bytes are valid UTF-8, so [`Source::as_str`] and [`Source::into_str`]
    /// do not validate them again.
    ///
    /// # SAFETY
    ///
    /// The first `len` bytes of the source must be valid UTF-8.
    #[inline]
    pub(crate) unsafe fn set_valid_utf8(&mut self) {
        self.is_valid_utf8 = true;
    }

    /// Copy `bytes` into `allocator`, and create a [`Source`] from the copy.
    ///
    /// Returns `None` if `bytes.len()` + [`PADDING`], rounded up to a multiple of [`ALIGNMENT`],
    /// exceeds `isize::MAX`.
    ///
    /// # SAFETY
    ///
    /// If `is_valid_utf8` is `true`, `bytes` must be valid UTF-8.
    ///
    /// [`PADDING`]: Self::PADDING
    /// [`ALIGNMENT`]: Self::ALIGNMENT
    //
    // `#[inline(never)]` to keep code size down. Otherwise this is inlined into every call site
    // of `Source::from_str` and `Source::from_bytes`, which is about 100 bytes at each one.
    #[inline(never)]
    unsafe fn copy_from(
        bytes: &[u8],
        is_valid_utf8: bool,
        source_type: SourceType,
        allocator: &'a Allocator,
    ) -> Option<Self> {
        let len = bytes.len();
        let layout = padded_layout(len)?;
        let ptr = allocator.alloc_layout(layout);

        // SAFETY: `ptr` points to a new allocation of `len + PADDING` bytes,
        // so it's valid for writing `len` bytes, and cannot overlap `bytes`
        unsafe { ptr.copy_from_nonoverlapping(NonNull::from(bytes).cast::<u8>(), len) };

        // SAFETY:
        // - `ptr` points to a new allocation of `len + PADDING` bytes in `allocator`'s arena.
        //   Nothing else has a pointer or reference to it.
        // - The first `len` bytes were initialized just above.
        // - Caller guarantees `bytes` is valid UTF-8 if `is_valid_utf8` is `true`.
        //   The first `len` bytes are a copy of `bytes`.
        // - `padded_layout` aligns the allocation on `ALIGNMENT`, so there are no bytes before `ptr`
        //   which must be readable.
        Some(unsafe { Self::from_raw_parts(ptr, len, is_valid_utf8, source_type, allocator) })
    }
}

/// Get [`Layout`] for `len` bytes of source, followed by [`PADDING`] bytes of padding,
/// aligned on [`ALIGNMENT`].
///
/// Returns `None` if `len` + [`PADDING`], rounded up to a multiple of [`ALIGNMENT`],
/// exceeds `isize::MAX` (the max size of an allocation).
///
/// [`PADDING`]: Source::PADDING
/// [`ALIGNMENT`]: Source::ALIGNMENT
fn padded_layout(len: usize) -> Option<Layout> {
    let size = len.checked_add(Source::PADDING)?;
    Layout::from_size_align(size, Source::ALIGNMENT).ok()
}

/// Check if a byte is a UTF-8 char boundary.
///
/// Implementation copied from std library.
#[expect(clippy::cast_possible_wrap)]
fn is_utf8_char_boundary(byte: u8) -> bool {
    // This is bit magic equivalent to: b < 128 || b >= 192
    (byte as i8) >= -0x40
}
