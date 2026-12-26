use std::{
    alloc::Layout,
    borrow::Cow,
    fmt::{self, Debug, Display, Write},
    hash::{Hash, Hasher},
    iter::FusedIterator,
    marker::PhantomData,
    ptr::NonNull,
    slice, str,
};

use oxc_allocator::{
    Allocator, CloneIn, CloneInOptions, Dummy, GetAllocator, clone_in::clone_in_alloc_size,
};
use oxc_span::ContentEq;

#[cfg(feature = "serialize")]
use oxc_estree::{ESTree, LoneSurrogatesString, Serializer as ESTreeSerializer};

use crate::{Ident, JSChar, JSStrBuilder, Str, wtf8::*};

#[path = "js_str/pattern.rs"]
mod pattern;

pub use pattern::JSStrPattern;

/// A packed representation of `len` and `flags` for `JSStr` - 64-bit platforms version.
///
/// Stored as a single `u64`, with `len` in lower 32 bits, `flags` in upper 32 bits.
///
/// `flags` is always either 0 (no lone surrogates) or 1 (has lone surrogates).
#[cfg(target_pointer_width = "64")]
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
struct LenAndFlags(u64);

#[cfg(target_pointer_width = "64")]
#[expect(clippy::inline_always)] // All methods are trivial
impl LenAndFlags {
    #[inline(always)]
    const fn new(len: u32, flags: u32) -> Self {
        Self((len as u64) | ((flags as u64) << 32))
    }

    #[expect(clippy::cast_possible_truncation)]
    #[inline(always)]
    const fn len(self) -> u32 {
        self.0 as u32
    }

    #[inline(always)]
    const fn flags(self) -> u32 {
        (self.0 >> 32) as u32
    }
}

/// A packed representation of `len` and `flags` for `JSStr` - 32-bit platforms version.
///
/// Stored as 2 separate `u32`s for `len` and `flags`.
/// This is preferable on 32-bit platforms, because it has alignment 4, so `JSStr` is 12 bytes, not 16.
///
/// `flags` is always either 0 (no lone surrogates) or 1 (has lone surrogates).
#[cfg(not(target_pointer_width = "64"))]
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(C)]
struct LenAndFlags {
    len: u32,
    flags: u32,
}

#[cfg(not(target_pointer_width = "64"))]
#[expect(clippy::inline_always)] // All methods are trivial
impl LenAndFlags {
    #[inline(always)]
    const fn new(len: u32, flags: u32) -> Self {
        Self { len, flags }
    }

    #[inline(always)]
    const fn len(self) -> u32 {
        self.len
    }

    #[inline(always)]
    const fn flags(self) -> u32 {
        self.flags
    }
}

/// An immutable JavaScript string borrowed from source text or arena memory.
///
/// JavaScript strings can contain lone surrogates, which Rust's [`str`] cannot represent.
///
/// [`JSStr`] stores [canonical WTF-8]:
/// * Unicode scalar values use UTF-8.
/// * Lone surrogates use three bytes.
/// * Surrogate pairs use one four-byte supplementary character.
///
/// # Invariants
///
/// * The bytes are canonical WTF-8. In particular, a lead surrogate encoding
///   cannot be immediately followed by a trail surrogate encoding.
/// * `has_lone_surrogate` is `true` if and only if the bytes encode at least 1 lone surrogate.
///   When `false`, the bytes are valid UTF-8.
/// * The pointer references `len` initialized bytes, valid and immutable for `'a`.
/// * The byte length fits in `u32` and does not exceed `isize::MAX`.
///
/// All constructors maintain these invariants.
/// * [`as_bytes`] exposes the bytes read-only.
/// * [`from_bytes_unchecked`] re-borrows them under the same invariants.
///
/// Consumers read the value with [`as_str`], [`chars`], or [`encode_utf16`].
/// Search methods such as [`contains`] inspect it without UTF-8 conversion.
///
/// Equality uses the canonical bytes, and UTF-8 values hash like `str`. Ordering
/// by these bytes would differ from JavaScript's UTF-16 ordering, so `JSStr`
/// does not implement `Ord`.
///
/// ```
/// # use oxc_allocator::Allocator;
/// # let allocator = Allocator::new();
/// use oxc_str::JSStrBuilder;
///
/// let mut builder = JSStrBuilder::new_in(&&allocator);
/// builder.push_code_unit(0xD800);
/// builder.push('a');
/// let s = builder.into_js_str();
///
/// assert_eq!(s.as_str(), None);
/// assert_eq!(s.encode_utf16().collect::<Vec<_>>(), [0xD800, 0x61]);
/// ```
///
/// Borrowing source text does not extend its lifetime:
///
/// ```compile_fail
/// # use oxc_str::JSStr;
/// let value;
/// {
///     let source = String::from("hello");
///     value = JSStr::from(source.as_str());
/// }
/// println!("{value:?}");
/// ```
///
/// Arena-backed strings prevent resetting the arena while still in use:
///
/// ```compile_fail
/// # use oxc_allocator::Allocator;
/// # use oxc_str::JSStrBuilder;
/// let mut allocator = Allocator::new();
/// let mut builder = JSStrBuilder::new_in(&&allocator);
/// builder.push_code_unit(0xD800);
/// let value = builder.into_js_str();
/// allocator.reset();
/// println!("{value:?}");
/// ```
///
/// [`str`]: prim@str
/// [canonical WTF-8]: https://wtf-8.codeberg.page/
/// [`as_bytes`]: Self::as_bytes
/// [`from_bytes_unchecked`]: Self::from_bytes_unchecked
/// [`as_str`]: Self::as_str
/// [`chars`]: Self::chars
/// [`encode_utf16`]: Self::encode_utf16
/// [`contains`]: Self::contains
#[derive(Clone, Copy)]
#[repr(C)]
pub struct JSStr<'a> {
    ptr: NonNull<u8>,
    len_and_flags: LenAndFlags,
    _marker: PhantomData<&'a [u8]>,
}

impl JSStr<'static> {
    /// Return the empty string without allocating.
    #[inline]
    pub const fn empty() -> Self {
        Self::from_str("")
    }
}

impl<'a> JSStr<'a> {
    /// Borrow UTF-8 bytes. Their validity already proves the WTF-8 invariant.
    ///
    /// # Panics
    /// Panics if `value.len()` exceeds `u32::MAX`.
    #[inline]
    const fn from_str(value: &'a str) -> Self {
        assert!(value.len() <= u32::MAX as usize, "JavaScript string exceeds u32::MAX bytes");
        // SAFETY: `str` is UTF-8 (thus canonical WTF-8 without surrogates),
        // and its bytes are immutable and valid for `'a`. The length was checked.
        unsafe { Self::from_bytes_unchecked(value.as_bytes(), false) }
    }

    /// Copy UTF-8 text into arena.
    ///
    /// # Panics
    /// Panics if the byte length exceeds `u32::MAX`.
    #[inline]
    pub fn from_str_in(value: &str, allocator: &impl GetAllocator<'a>) -> Self {
        // Check the length before allocating or copying.
        JSStr::from(value).clone_in(allocator.allocator())
    }

    /// Borrow a borrowed `Cow`, or copy an owned one into the arena, like [`Str::from_cow_in`].
    ///
    /// # Panics
    /// Panics if the byte length exceeds `u32::MAX`.
    #[inline]
    pub fn from_cow_in(value: &Cow<'a, str>, allocator: &impl GetAllocator<'a>) -> Self {
        match value {
            Cow::Borrowed(value) => JSStr::from(*value),
            Cow::Owned(value) => JSStr::from_str_in(value, allocator),
        }
    }

    /// Concatenate JavaScript strings into an arena.
    ///
    /// Leading and trailing surrogates pair across string boundaries, including empty strings between them.
    /// Inputs are copied into the destination arena.
    ///
    /// # Panics
    /// Panics if the sum of input byte lengths exceeds `u32::MAX` or `isize::MAX`.
    #[inline]
    pub fn from_js_strs_array_in<const N: usize>(
        strings: [JSStr<'_>; N],
        allocator: &impl GetAllocator<'a>,
    ) -> Self {
        let capacity = strings
            .iter()
            .try_fold(0usize, |len, value| len.checked_add(value.len()))
            .expect("JavaScript string capacity overflow");
        let mut builder = JSStrBuilder::with_capacity_in(capacity, allocator);
        for value in strings {
            builder.push_js_str(value);
        }
        builder.into_js_str()
    }

    /// Borrow the value as an arena [`Str`], or return `None` if it contains a lone surrogate.
    ///
    /// This is [`as_str`] for consumers that store the value in the AST.
    ///
    /// [`as_str`]: Self::as_str
    #[inline]
    pub fn as_arena_str(self) -> Option<Str<'a>> {
        self.as_str().map(Str::from)
    }

    /// Borrow the value as UTF-8, or return `None` if it contains a lone surrogate.
    ///
    /// This checks the cached flag in O(1). It does not scan the bytes.
    #[inline]
    pub fn as_str(self) -> Option<&'a str> {
        if self.has_lone_surrogate() {
            None
        } else {
            // SAFETY: By `JSStr`'s invariant, canonical WTF-8 with no lone surrogates
            // is valid UTF-8
            Some(unsafe { str::from_utf8_unchecked(self.as_bytes()) })
        }
    }

    /// Return the byte length of the WTF-8 representation.
    ///
    /// Use [`len_utf16`] for JavaScript's string length.
    ///
    /// [`len_utf16`]: Self::len_utf16
    #[inline]
    pub const fn len(self) -> usize {
        self.len_and_flags.len() as usize
    }

    /// Return whether the string is empty.
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.len_and_flags.len() == 0
    }

    /// Return whether the string contains a lone surrogate.
    ///
    /// This checks the cached flag in O(1). It does not scan the bytes.
    #[inline]
    pub const fn has_lone_surrogate(self) -> bool {
        self.len_and_flags.flags() & 1 != 0
    }

    /// Count UTF-16 code units, including lone surrogates.
    ///
    /// This scans the bytes in O(n) time.
    pub fn len_utf16(self) -> usize {
        // Every non-continuation byte starts one code point.
        // Four-byte code points contribute a second code unit.
        // Valid WTF-8 has no other bytes >= `FOUR_BYTE_TAG`, so this counts code units
        // without decoding individual points.
        // The count cannot exceed the u32 byte length. Narrow sums allow more SIMD lanes.
        self.as_bytes()
            .iter()
            .map(|&byte| {
                u32::from(byte & !CONT_MASK != CONT_TAG) + u32::from(byte >= FOUR_BYTE_TAG)
            })
            .sum::<u32>() as usize
    }

    /// Iterate code points. Paired surrogates yield one supplementary `JSChar`.
    #[inline]
    pub fn chars(self) -> impl FusedIterator<Item = JSChar> + Clone + 'a {
        JSChars { remaining: self.as_bytes() }
    }

    /// Iterate UTF-16 code units, preserving lone surrogates.
    #[inline]
    pub fn encode_utf16(self) -> impl FusedIterator<Item = u16> + Clone + 'a {
        EncodeUtf16 { chars: JSChars { remaining: self.as_bytes() }, pending: 0 }
    }

    /// Return whether the value contains `pattern`.
    ///
    /// See [`JSStrPattern`] for the accepted patterns and how they treat lone surrogates.
    /// Like `str::contains`, an empty text pattern always matches.
    ///
    /// ```
    /// # use oxc_allocator::Allocator;
    /// # let allocator = Allocator::new();
    /// use oxc_str::JSStrBuilder;
    ///
    /// let mut builder = JSStrBuilder::new_in(&&allocator);
    /// builder.push_str("a\n");
    /// builder.push_code_unit(0xD800);
    /// let value = builder.into_js_str();
    /// assert_eq!(value.as_str(), None);
    /// assert!(value.contains('\n'));
    /// assert!(!value.contains("ab"));
    /// ```
    #[inline]
    pub fn contains<P: JSStrPattern>(self, pattern: P) -> bool {
        pattern.find_in(self).is_some()
    }

    /// Return whether the value starts with `pattern`.
    ///
    /// See [`JSStrPattern`] for the accepted patterns and how they treat lone surrogates.
    #[inline]
    pub fn starts_with<P: JSStrPattern>(self, pattern: P) -> bool {
        pattern.is_prefix_of(self)
    }

    /// Return whether the value ends with `pattern`.
    ///
    /// See [`JSStrPattern`] for the accepted patterns and how they treat lone surrogates.
    #[inline]
    pub fn ends_with<P: JSStrPattern>(self, pattern: P) -> bool {
        pattern.is_suffix_of(self)
    }

    /// Return the byte offset of the first match of `pattern`, or `None`.
    ///
    /// Like `str::find`, the offset counts bytes of the encoded value,
    /// here its WTF-8 representation, not UTF-16 code units.
    /// It can be compared with [`len`] and with other offsets from the same value.
    /// See [`JSStrPattern`] for the accepted patterns.
    ///
    /// [`len`]: Self::len
    #[inline]
    pub fn find<P: JSStrPattern>(self, pattern: P) -> Option<usize> {
        pattern.find_in(self)
    }

    /// Return the byte offset of the last match of `pattern`, or `None`.
    ///
    /// The offset has the same meaning as for [`find`].
    ///
    /// [`find`]: Self::find
    #[inline]
    pub fn rfind<P: JSStrPattern>(self, pattern: P) -> Option<usize> {
        pattern.rfind_in(self)
    }

    /// Return an adapter that implements [`Display`], like [`Path::display`].
    ///
    /// UTF-8 text is written as is, and each lone surrogate is written as `\uXXXX` in lowercase hex.
    /// The output is for diagnostics, not for source code. It is not injective: `"\uD800"` and
    /// `"\\ud800"` both print as `\ud800`, so never compare or key by it.
    ///
    /// [`Path::display`]: std::path::Path::display
    #[inline]
    pub fn display(self) -> impl Display + 'a {
        JSStrDisplay(self)
    }

    /// Borrow the underlying canonical WTF-8 bytes.
    ///
    /// Together with [`has_lone_surrogate`], the bytes are a complete representation.
    /// Storage held outside an arena can keep them and convert back to a [`JSStr`]
    /// with [`from_bytes_unchecked`].
    ///
    /// [`has_lone_surrogate`]: Self::has_lone_surrogate
    /// [`from_bytes_unchecked`]: Self::from_bytes_unchecked
    #[inline]
    pub fn as_bytes(self) -> &'a [u8] {
        // SAFETY: `JSStr`'s pointer references `len` initialized bytes, valid
        // and immutable for `'a`, including the zero-length case.
        unsafe { slice::from_raw_parts(self.ptr.as_ptr(), self.len()) }
    }

    /// Borrow bytes whose encoding and metadata have already been established,
    /// such as bytes previously taken from [`as_bytes`] together with the lone surrogate flag.
    ///
    /// # SAFETY
    ///
    /// * `bytes` must be canonical WTF-8 - valid WTF-8 in which a lead surrogate encoding
    ///   is never followed by a trail surrogate encoding.
    /// * `has_lone_surrogate` must exactly describe whether they encode a lone surrogate.
    /// * `bytes.len()` must fit in `u32`.
    ///
    /// The `&[u8]` reference itself guarantees initialization, immutability, lifetime,
    /// and that `bytes.len()` cannot exceed `isize::MAX`.
    ///
    /// [`as_bytes`]: Self::as_bytes
    #[inline]
    pub const unsafe fn from_bytes_unchecked(bytes: &'a [u8], has_lone_surrogate: bool) -> Self {
        #[expect(clippy::cast_possible_truncation, reason = "caller guarantees length fits")]
        let len = bytes.len() as u32;
        let flags = if has_lone_surrogate { 1 } else { 0 };

        Self {
            ptr: NonNull::from_ref(bytes).cast(),
            len_and_flags: LenAndFlags::new(len, flags),
            _marker: PhantomData,
        }
    }
}

/// SAFETY: The only referenced storage is an immutable byte slice valid for `'a`.
/// `JSStr` exposes neither mutation nor an allocator reference.
unsafe impl Send for JSStr<'_> {}
/// SAFETY: Sharing `JSStr` only shares immutable bytes, as with `&[u8]`.
unsafe impl Sync for JSStr<'_> {}

impl<'a> From<&'a str> for JSStr<'a> {
    /// Borrow UTF-8 without allocating.
    ///
    /// # Panics
    /// Panics if `value.len()` exceeds `u32::MAX`.
    #[inline]
    fn from(value: &'a str) -> Self {
        Self::from_str(value)
    }
}

impl<'a> From<Str<'a>> for JSStr<'a> {
    #[inline]
    fn from(value: Str<'a>) -> Self {
        Self::from(value.as_str())
    }
}

impl<'a> From<Ident<'a>> for JSStr<'a> {
    #[inline]
    fn from(value: Ident<'a>) -> Self {
        Self::from(value.as_str())
    }
}

impl PartialEq for JSStr<'_> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl Eq for JSStr<'_> {}

impl PartialEq<str> for JSStr<'_> {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl PartialEq<&str> for JSStr<'_> {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self == *other
    }
}

impl PartialEq<JSStr<'_>> for str {
    #[inline]
    fn eq(&self, other: &JSStr<'_>) -> bool {
        other == self
    }
}

impl PartialEq<JSStr<'_>> for &str {
    #[inline]
    fn eq(&self, other: &JSStr<'_>) -> bool {
        other == *self
    }
}

impl PartialEq<Ident<'_>> for JSStr<'_> {
    #[inline]
    fn eq(&self, other: &Ident<'_>) -> bool {
        self == other.as_str()
    }
}

impl PartialEq<JSStr<'_>> for Ident<'_> {
    #[inline]
    fn eq(&self, other: &JSStr<'_>) -> bool {
        other == self.as_str()
    }
}

impl Hash for JSStr<'_> {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Match `str` hashing so UTF-8 values hash like `str` and `Str`.
        match self.as_str() {
            Some(value) => value.hash(state),
            None => self.as_bytes().hash(state),
        }
    }
}

impl Debug for JSStr<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_char('"')?;
        for c in self.chars() {
            if let Some(c) = c.to_char() {
                // `char::escape_debug` escapes a quote for `char` literals.
                // `str`'s `Debug` prints it plain, and this output is a string.
                if c == '\'' {
                    f.write_char(c)?;
                } else {
                    for escaped in c.escape_debug() {
                        f.write_char(escaped)?;
                    }
                }
            } else {
                write!(f, "\\u{:04x}", c.to_u32())?;
            }
        }
        f.write_char('"')
    }
}

/// [`Display`] adapter returned by [`JSStr::display`].
struct JSStrDisplay<'a>(JSStr<'a>);

impl Display for JSStrDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(value) = self.0.as_str() {
            return f.write_str(value);
        }
        for c in self.0.chars() {
            if let Some(c) = c.to_char() {
                f.write_char(c)?;
            } else {
                write!(f, "\\u{:04x}", c.to_u32())?;
            }
        }
        Ok(())
    }
}

impl ContentEq for JSStr<'_> {
    #[inline]
    fn content_eq(&self, other: &Self) -> bool {
        self == other
    }
}

#[cfg(feature = "serialize")]
impl ESTree for JSStr<'_> {
    #[inline]
    fn serialize<S: ESTreeSerializer>(&self, serializer: S) {
        if let Some(value) = self.as_str() {
            value.serialize(serializer);
        } else {
            LoneSurrogatesString(self.chars().map(JSChar::to_u32)).serialize(serializer);
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSStr<'_> {
    type Cloned = JSStr<'new_alloc>;

    #[inline]
    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> JSStr<'new_alloc> {
        let bytes: &[u8] = match options.shared_bytes(self.as_bytes()) {
            Some(bytes) => bytes,
            None => allocator.alloc_slice_copy(self.as_bytes()),
        };
        // `bytes` is in the `'new_alloc` arena, so lives for `'new_alloc`.
        // Copying the bytes doesn't alter length or flags, only the pointer.
        JSStr {
            ptr: NonNull::from_ref(bytes).cast(),
            len_and_flags: self.len_and_flags,
            _marker: PhantomData,
        }
    }

    #[inline]
    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        if options.shared_bytes(self.as_bytes()).is_some() {
            0
        } else {
            clone_in_alloc_size(Layout::for_value(self.as_bytes()))
        }
    }
}

impl<'a> Dummy<'a> for JSStr<'a> {
    #[inline]
    fn dummy(_allocator: &'a Allocator) -> Self {
        JSStr::empty()
    }
}

/// Iterator over [`JSChar`]s comprising a [`JSStr`].
//
// `remaining` is always canonical WTF-8 that starts and ends at code-point boundaries.
#[derive(Clone)]
struct JSChars<'a> {
    remaining: &'a [u8],
}

impl Iterator for JSChars<'_> {
    type Item = JSChar;

    #[inline]
    fn next(&mut self) -> Option<JSChar> {
        let (&first, rest) = self.remaining.split_first()?;
        let (value, len) = if first.is_ascii() {
            (u32::from(first), 0)
        } else {
            // SAFETY: `remaining` is complete, valid WTF-8 at a code-point boundary.
            // Its leading byte therefore determines how many continuation bytes are present.
            // Their bit patterns and the encoding's range restrictions guarantee a value <= 0x10_FFFF.
            unsafe {
                let second = u32::from(*rest.get_unchecked(0) & CONT_MASK);
                if first < THREE_BYTE_TAG {
                    ((u32::from(first & TWO_BYTE_MASK) << 6) | second, 1)
                } else {
                    let third = u32::from(*rest.get_unchecked(1) & CONT_MASK);
                    if first < FOUR_BYTE_TAG {
                        ((u32::from(first & THREE_BYTE_MASK) << 12) | (second << 6) | third, 2)
                    } else {
                        let fourth = u32::from(*rest.get_unchecked(2) & CONT_MASK);
                        let first = u32::from(first & FOUR_BYTE_MASK);
                        ((first << 18) | (second << 12) | (third << 6) | fourth, 3)
                    }
                }
            }
        };
        // SAFETY: The complete code point has `len` continuation bytes, as established above.
        // The suffix begins at the next code-point boundary.
        self.remaining = unsafe { rest.get_unchecked(len..) };
        // SAFETY: Decoding valid WTF-8 produces a code point <= 0x10_FFFF
        Some(unsafe { JSChar::from_u32_unchecked(value) })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.remaining.len();
        (len.div_ceil(char::MAX_LEN_UTF8), Some(len))
    }
}

impl DoubleEndedIterator for JSChars<'_> {
    #[inline]
    fn next_back(&mut self) -> Option<JSChar> {
        // The last non-continuation byte starts the final code point,
        // and the bytes after it are exactly that code point's continuation bytes.
        let start = self.remaining.iter().rposition(|&byte| byte & !CONT_MASK != CONT_TAG)?;
        let (rest, last) = self.remaining.split_at(start);
        self.remaining = rest;
        // `last` is one complete code point, so it is valid WTF-8 at a code-point boundary.
        JSChars { remaining: last }.next()
    }
}

impl FusedIterator for JSChars<'_> {}

/// Iterator over `u16` code units comprising a [`JSStr`].
#[derive(Clone)]
struct EncodeUtf16<'a> {
    chars: JSChars<'a>,
    /// 0 when empty, otherwise a trailing surrogate (which cannot be 0).
    pending: u16,
}

impl Iterator for EncodeUtf16<'_> {
    type Item = u16;

    #[inline]
    #[expect(clippy::cast_possible_truncation, reason = "code units are masked or range-checked")]
    fn next(&mut self) -> Option<u16> {
        if self.pending != 0 {
            let trail = self.pending;
            self.pending = 0;
            return Some(trail);
        }
        let value = self.chars.next()?.to_u32();
        if value < SUPPLEMENTARY_MIN {
            Some(value as u16)
        } else {
            let offset = value - SUPPLEMENTARY_MIN;
            self.pending = (TRAIL_SURROGATE_MIN | (offset & SURROGATE_PAYLOAD_MASK)) as u16;
            Some((LEAD_SURROGATE_MIN | (offset >> 10)) as u16)
        }
    }
}

impl FusedIterator for EncodeUtf16<'_> {}

#[cfg(test)]
#[path = "js_str/tests.rs"]
mod tests;
