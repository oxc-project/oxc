use std::{
    alloc::Layout,
    cell::Cell,
    cmp::max,
    hash::{BuildHasher, Hash},
    marker::PhantomData,
    mem::MaybeUninit,
    ptr::NonNull,
    slice, str,
};

use crate::{Allocator, Box, HashMap, HashSet, Vec};

/// How [`CloneIn`] clones semantic IDs. Set in [`CloneInOptions::semantic_ids`].
///
/// * [`CloneInSemanticIds::With`] to clone by copying current value.
/// * [`CloneInSemanticIds::Without`] to clone by substituting a dummy value -
///   `NonMaxU32(0)` for a plain ID, `None` for an optional ID.
///
/// This is designed so that cloning semantic IDs is branchless and cheap.
/// See `SemanticId` trait in `oxc_syntax` crate.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum CloneInSemanticIds {
    With = 0,
    Without = u32::MAX,
}

/// Options for [`CloneIn::clone_in_impl`] and [`CloneIn::clone_in_size`].
///
/// [`new`] copies every string, so the clone doesn't borrow from the original.
/// [`share_source_uncloned`] and [`share_source_cloned`] clone strings inside a source text as
/// slices of that text, or of a copy of it, instead.
///
/// `'a` is the lifetime of the text which strings are cloned as slices of. `'f` is the lifetime of
/// the borrow of the source text, which can't change while the options exist.
///
/// [`new`]: Self::new
/// [`share_source_uncloned`]: Self::share_source_uncloned
/// [`share_source_cloned`]: Self::share_source_cloned
#[derive(Clone, Copy)]
pub struct CloneInOptions<'a, 'f> {
    /// How to clone semantic IDs.
    pub semantic_ids: CloneInSemanticIds,
    /// Set by [`share_source_uncloned`] and [`share_source_cloned`].
    ///
    /// [`share_source_uncloned`]: Self::share_source_uncloned
    /// [`share_source_cloned`]: Self::share_source_cloned
    source: Option<CloneInSource<'a, 'f>>,
}

/// A source text `from`, and the text `to` which strings inside `from` are cloned as slices of.
///
/// Both ways to create it guarantee that `to` has the same contents as `from`, and both borrow
/// `from`, so it can't change while this exists. So a string inside `from` has the same bytes as
/// `to` at the same offset, and `to` can be sliced there without checking the bytes.
#[derive(Clone, Copy)]
struct CloneInSource<'a, 'f> {
    /// The text which strings inside `from` are cloned as slices of. Same length as `from`.
    to: &'a str,
    /// Address of the start of `from`.
    from_addr: usize,
    /// Borrows `from`.
    from_borrow: PhantomData<&'f str>,
}

impl<'a> CloneInSource<'a, 'a> {
    /// `to` is `from` itself.
    #[inline]
    fn new_uncloned(from: &'a str) -> Self {
        Self { to: from, from_addr: from.as_ptr().addr(), from_borrow: PhantomData }
    }
}

impl<'a, 'f> CloneInSource<'a, 'f> {
    /// `to` is a copy of `from` in `allocator`.
    #[inline]
    fn new_cloned(from: &'f str, allocator: &'a Allocator) -> Self {
        let to = allocator.alloc_str(from);
        Self { to, from_addr: from.as_ptr().addr(), from_borrow: PhantomData }
    }
}

impl CloneInOptions<'_, '_> {
    /// Options which clone semantic IDs as `semantic_ids` says, and copy every string.
    #[inline]
    pub const fn new(semantic_ids: CloneInSemanticIds) -> Self {
        Self { semantic_ids, source: None }
    }

    /// Clone strings inside `from` as slices of `from` itself, instead of copying them.
    ///
    /// A string is inside `from` if all its bytes are. Any other string is copied.
    ///
    /// The clone borrows `from`, so use this to clone into the arena `from` is in, or if `from`
    /// outlives the clone. For an AST, `from` is `Program::source_text`, which the parser keeps
    /// most strings as slices of. `Parser::new` parses the caller's text in place, so `from` is
    /// that text. To drop the arena `from` is in, use [`share_source_cloned`] instead.
    ///
    /// `from` can't change while the options exist:
    ///
    /// ```compile_fail,E0502
    /// use oxc_allocator::{CloneInOptions, CloneInSemanticIds};
    ///
    /// let mut from = String::from("let foo = bar;");
    /// let options = CloneInOptions::new(CloneInSemanticIds::Without).share_source_uncloned(&from);
    /// from.push(';');
    /// let _ = options;
    /// ```
    ///
    /// [`share_source_cloned`]: Self::share_source_cloned
    #[inline]
    #[must_use]
    pub fn share_source_uncloned(self, from: &str) -> CloneInOptions<'_, '_> {
        let source = CloneInSource::new_uncloned(from);
        CloneInOptions { semantic_ids: self.semantic_ids, source: Some(source) }
    }

    /// Copy `from` into `allocator`, and clone strings inside `from` as slices of the copy,
    /// instead of copying each of them.
    ///
    /// A string is inside `from` if all its bytes are. Any other string is copied.
    ///
    /// The clone doesn't borrow `from`, so the arena `from` is in can be dropped. The copy is
    /// allocated when the options are created, so include its size in the clone's.
    /// [`share_source_uncloned`] gives the same size as these options, without allocating:
    ///
    /// ```
    /// use oxc_allocator::{Allocator, CloneIn, CloneInOptions, CloneInSemanticIds, Vec};
    ///
    /// let source = String::from("let foo = bar;");
    /// let allocator = Allocator::default();
    /// let allocator = &allocator;
    /// let original = Vec::from_iter_in([&source[4..7], &source[10..13]], &allocator);
    ///
    /// let options = CloneInOptions::new(CloneInSemanticIds::Without);
    /// let size = original.clone_in_size(&options.share_source_uncloned(&source))
    ///     + source.as_str().clone_in_size(&options);
    /// let new_allocator = Allocator::with_capacity(size);
    /// let options = options.share_source_cloned(&source, &new_allocator);
    /// let cloned = original.clone_in_with_options(&options, &new_allocator);
    /// drop(source);
    ///
    /// assert_eq!(cloned.as_slice(), &["foo", "bar"]);
    /// assert!(new_allocator.used_bytes() <= size);
    /// ```
    ///
    /// [`share_source_uncloned`]: Self::share_source_uncloned
    #[inline]
    #[must_use]
    pub fn share_source_cloned<'s, 'f>(
        self,
        from: &'f str,
        allocator: &'s Allocator,
    ) -> CloneInOptions<'s, 'f> {
        let source = CloneInSource::new_cloned(from, allocator);
        CloneInOptions { semantic_ids: self.semantic_ids, source: Some(source) }
    }
}

impl<'a> CloneInOptions<'a, '_> {
    /// The slice of the shared text which `s` is cloned as, or `None` if `s` is copied.
    /// See [`share_source_uncloned`](Self::share_source_uncloned).
    ///
    /// For hand-written [`CloneIn`] impls of string types.
    #[inline]
    pub fn shared_str(&self, s: &str) -> Option<&'a str> {
        match &self.source {
            Some(source) => source.shared_str(s),
            None => None,
        }
    }

    /// The slice of the shared text which `bytes` is cloned as, or `None` if `bytes` is copied.
    /// See [`share_source_uncloned`](Self::share_source_uncloned).
    ///
    /// For hand-written [`CloneIn`] impls of string types.
    #[inline]
    pub fn shared_bytes(&self, bytes: &[u8]) -> Option<&'a [u8]> {
        match &self.source {
            Some(source) => source.shared_bytes(bytes),
            None => None,
        }
    }
}

impl<'a> CloneInSource<'a, '_> {
    #[inline]
    fn shared_str(&self, s: &str) -> Option<&'a str> {
        let bytes = self.shared_bytes(s.as_bytes())?;
        // SAFETY: `s` is inside `from`, which is borrowed, so `to` has the same bytes as `s` at
        // the same offset. `bytes` is those bytes, which are valid UTF-8, as `s` is a `str`.
        Some(unsafe { str::from_utf8_unchecked(bytes) })
    }

    #[inline]
    fn shared_bytes(&self, bytes: &[u8]) -> Option<&'a [u8]> {
        // An address before `from` wraps around to an offset larger than any length.
        // `to` has the same length as `from`, so this checks that `bytes` is inside `from`.
        let offset = bytes.as_ptr().addr().wrapping_sub(self.from_addr);
        if offset <= self.to.len() && bytes.len() <= self.to.len() - offset {
            // SAFETY: `offset + bytes.len() <= self.to.len()`, checked above
            Some(unsafe { self.to.as_bytes().get_unchecked(offset..offset + bytes.len()) })
        } else {
            None
        }
    }
}

// The options which `CloneIn::clone_in` and `CloneIn::clone_in_with_semantic_ids` pass.
// As `static`s, they have the same address in every call, so when nothing calls the clone code with
// other options, LLVM propagates them into it as constants. That removes the semantic ID logic and
// the shared source checks. Options created at each call site have a new address each time, so
// LLVM can't propagate them.
static WITHOUT_SEMANTIC_IDS: CloneInOptions<'static, 'static> =
    CloneInOptions::new(CloneInSemanticIds::Without);
static WITH_SEMANTIC_IDS: CloneInOptions<'static, 'static> =
    CloneInOptions::new(CloneInSemanticIds::With);

/// A trait to explicitly clone an object into an arena allocator.
///
/// As a convention `Cloned` associated type should always be the same as `Self`,
/// It'd only differ in the lifetime, Here's an example:
///
/// ```
/// # use oxc_allocator::{Allocator, CloneIn, CloneInOptions, Vec};
/// # struct Struct<'a> {a: Vec<'a, u8>, b: u8}
///
/// impl<'old_alloc, 'new_alloc> CloneIn<'new_alloc> for Struct<'old_alloc> {
///     type Cloned = Struct<'new_alloc>;
///
///     fn clone_in_impl(
///         &self,
///         options: &CloneInOptions<'new_alloc, '_>,
///         allocator: &'new_alloc Allocator,
///     ) -> Self::Cloned {
///         Struct {
///             a: self.a.clone_in_impl(options, allocator),
///             b: self.b.clone_in_impl(options, allocator),
///         }
///     }
///
///     fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
///         self.a.clone_in_size(options) + self.b.clone_in_size(options)
///     }
/// }
/// ```
///
/// Implementations of this trait on non-allocated items usually delegate to `Clone::clone`.
/// However, it **isn't** guaranteed.
pub trait CloneIn<'new_alloc>: Sized {
    /// The type of the cloned object.
    ///
    /// This should always be `Self` with a different lifetime.
    type Cloned;

    /// Clone `self` into the given `allocator`. `allocator` may be the same one
    /// that `self` is already in.
    // `#[inline(always)]` because it just delegates to `clone_in_impl`.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn clone_in(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(&WITHOUT_SEMANTIC_IDS, allocator)
    }

    /// Almost identical as `clone_in`, but for some special type, it will also clone the semantic ids.
    /// Please use this method only if you make sure semantic info is synced with the ast node.
    // `#[inline(always)]` because it just delegates to `clone_in_impl`.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(&WITH_SEMANTIC_IDS, allocator)
    }

    /// Clone `self` into `allocator` with the given `options`.
    // `#[inline(always)]` because it just delegates to `clone_in_impl`.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn clone_in_with_options(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        self.clone_in_impl(options, allocator)
    }

    /// Clone `self` into `allocator`, threading the options as a runtime value rather than as
    /// separate methods.
    ///
    /// This is the method that implementors provide.
    /// `clone_in`, `clone_in_with_semantic_ids` and `clone_in_with_options` are thin wrappers around it.
    ///
    /// It exists so the `CloneIn` derive can emit a *single* recursive traversal that serves all of them.
    /// This is instead of monomorphizing near-identical traversals over the whole AST.
    /// ID fields copy existing values when `options.semantic_ids == CloneInSemanticIds::With`,
    /// and reset to their default when `CloneInSemanticIds::Without`.
    ///
    /// Prefer calling `clone_in`, `clone_in_with_semantic_ids` or `clone_in_with_options` at call
    /// sites. They name the intent and delegate here.
    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned;

    /// Upper bound of the arena space which [`clone_in_impl`] uses to clone `self` with `options`.
    ///
    /// The size counts the strings which `options` copy, but not the copy of the source text which
    /// [`CloneInOptions::share_source_cloned`] makes. Options from
    /// [`CloneInOptions::share_source_uncloned`] with the same source text give the same size,
    /// without making that copy.
    ///
    /// An [`Allocator`] created with [`Allocator::with_capacity`] of this size holds the clone
    /// without growing. Each allocation counts as [`clone_in_alloc_size`] of its layout.
    ///
    /// The `CloneIn` derive implements it. A hand-written impl adds up the sizes of the fields it
    /// clones with `clone_in_impl`, plus [`clone_in_alloc_size`] of each allocation it makes itself.
    ///
    /// [`clone_in_impl`]: Self::clone_in_impl
    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize;
}

/// The alignment which most allocations have: 8 on 64-bit, 4 on 32-bit.
const TYPICAL_ALIGNMENT: usize = align_of::<usize>();

/// Upper bound of the arena space one allocation of `layout` uses, as [`CloneIn::clone_in_size`]
/// counts it. For hand-written `clone_in_size` impls of types which allocate directly.
///
/// Let `W` be the alignment of `usize` (8 on 64-bit, 4 on 32-bit). An allocation aligned on at
/// most `W` counts as its size rounded up to a multiple of `W`. One aligned on more counts as its
/// size rounded up to its alignment, plus `align - W`. That is enough in whatever order the
/// allocations are made: the arena allocates downwards from a 16-aligned address, and each
/// allocation starts at most its count below the previous start rounded down to a multiple of
/// `W`. The sum can exceed the space used by up to `W - 1` bytes per allocation, plus the extra
/// alignment counted.
///
/// If a type doesn't allocate when empty, don't call this method with an zero-size `Layout`.
/// If the `Layout`'s alignment is higher than `align_of::<usize>()`, this method returns
/// a non-zero value, which would be inaccurate.
//
// `#[inline(always)]` so it's const-folded. `layout.align()` is a constant for `T` or `[T]`,
// and `layout.size()` is a constant for `T`.
#[expect(clippy::inline_always)]
#[inline(always)]
pub const fn clone_in_alloc_size(layout: Layout) -> usize {
    if layout.align() <= TYPICAL_ALIGNMENT {
        round_up_to_alignment(layout.size(), TYPICAL_ALIGNMENT)
    } else {
        // A `Layout`'s size doesn't have to be a multiple of its alignment
        let rounded_size = round_up_to_alignment(layout.size(), layout.align());
        let padding = layout.align() - TYPICAL_ALIGNMENT;
        rounded_size + padding
    }
}

/// Round `size` up to a multiple of `align`, which must be a power of 2.
///
/// Same as `size.next_multiple_of(align)`, including when it overflows, which is only if
/// the result is more than `usize::MAX`. But LLVM doesn't always optimize `next_multiple_of`
/// to this mask, even when `align` is a constant.
//
// `#[inline(always)]` so that a constant `align` is folded into the mask.
// Code using the result can also see that it's a multiple of `align`, and optimize with that.
#[expect(clippy::inline_always)]
#[inline(always)]
const fn round_up_to_alignment(size: usize, align: usize) -> usize {
    debug_assert!(align.is_power_of_two());
    (size + align - 1) & !(align - 1)
}

impl<'alloc, T, C> CloneIn<'alloc> for Option<T>
where
    T: CloneIn<'alloc, Cloned = C>,
{
    type Cloned = Option<C>;

    #[inline]
    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'alloc, '_>,
        allocator: &'alloc Allocator,
    ) -> Self::Cloned {
        self.as_ref().map(|it| it.clone_in_impl(options, allocator))
    }

    #[inline]
    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        self.as_ref().map_or(0, |it| it.clone_in_size(options))
    }
}

impl<'new_alloc, T, C> CloneIn<'new_alloc> for Box<'_, T>
where
    T: CloneIn<'new_alloc, Cloned = C>,
{
    type Cloned = Box<'new_alloc, C>;

    #[inline]
    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Box::new_in(self.as_ref().clone_in_impl(options, allocator), &allocator)
    }

    #[inline]
    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        // `T::Cloned` is `T` with another lifetime, so it has the same layout
        clone_in_alloc_size(Layout::new::<T>()) + self.as_ref().clone_in_size(options)
    }
}

impl<'new_alloc, T, C> CloneIn<'new_alloc> for crate::ArenaRow<'_, T>
where
    T: CloneIn<'new_alloc, Cloned = C>,
{
    type Cloned = crate::ArenaRow<'new_alloc, C>;

    #[inline]
    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        crate::ArenaRow::new_in(self.as_ref().clone_in_impl(options, allocator), &allocator)
    }

    #[inline]
    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        // Each new slab charges at most twice the strides since the last growth.
        // For each alignment class the total reserved capacity is bounded
        // by twice the sum of strides, including the last partial page.
        // On 32-bit platforms pages can need padding beyond pointer alignment.
        let layout = Layout::new::<C>();
        let reserved = if crate::rows::Rows::uses_page(layout) {
            2 * clone_in_alloc_size(layout.align_to(8).unwrap())
        } else {
            clone_in_alloc_size(layout)
        };
        reserved + self.as_ref().clone_in_size(options)
    }
}

impl<'new_alloc, T, C> CloneIn<'new_alloc> for Box<'_, [T]>
where
    T: CloneIn<'new_alloc, Cloned = C>,
{
    type Cloned = Box<'new_alloc, [C]>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        let ptr = clone_slice_in(self.as_ref(), options, allocator);

        // SAFETY: `ptr` points to the cloned `[C]`, allocated in `allocator`'s arena.
        // The returned `Box`'s lifetime matches the `Allocator` the data was allocated in.
        unsafe { Box::from_non_null(ptr) }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        clone_slice_in_size(self.as_ref(), options)
    }
}

impl<'new_alloc, T, C> CloneIn<'new_alloc> for Vec<'_, T>
where
    T: CloneIn<'new_alloc, Cloned = C>,
    // TODO: This lifetime bound possibly shouldn't be required.
    // https://github.com/oxc-project/oxc/pull/9656#issuecomment-2719762898
    C: 'new_alloc,
{
    type Cloned = Vec<'new_alloc, C>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        let slice = self.as_slice();

        // Empty `Vec`s are common in ASTs. Short-circuit to skip making a zero-sized allocation.
        if slice.is_empty() {
            return Vec::new_in(&allocator);
        }

        let ptr = clone_slice_in(slice, options, allocator);
        let len = slice.len();

        // Reconstruct a `Vec` owning the cloned `[C]`. Length and capacity are both `slice.len()`:
        // the allocation holds exactly the cloned elements, with no spare capacity.
        // SAFETY: `ptr` points to `len` initialized `C`s allocated in `allocator`'s arena,
        // valid for the returned `Vec`'s lifetime (tied to `allocator`).
        unsafe { Vec::from_raw_parts_in(ptr.cast::<C>(), len, len, &allocator) }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        // Matches the empty `Vec` short-circuit in `CloneIn`, which makes no allocation.
        if self.is_empty() { 0 } else { clone_slice_in_size(self.as_slice(), options) }
    }
}

/// [`CloneIn::clone_in_size`] of the allocation `clone_slice_in` makes for `slice`, and of its items.
#[inline]
fn clone_slice_in_size<'new_alloc, T: CloneIn<'new_alloc>>(
    slice: &[T],
    options: &CloneInOptions<'_, '_>,
) -> usize {
    clone_in_alloc_size(Layout::for_value(slice))
        + slice.iter().map(|item| item.clone_in_size(options)).sum::<usize>()
}

/// Allocate space for a clone of `slice` in `allocator`'s arena, clone each item of `slice` into
/// it (via [`CloneIn::clone_in_impl`]), and return a pointer to the resulting initialized `[C]`.
///
/// Shared by the `Box<[T]>` and `Vec<T>` [`CloneIn`] impls - the only part not shared between them
/// is wrapping the returned pointer back up as a `Box` or `Vec`.
///
/// `#[inline]` so the compile-time layout check and the allocation const-fold into each caller,
/// and callers optimize around the returned pointer (e.g. the `Vec` impl's raw-parts reconstruction).
#[inline]
fn clone_slice_in<'new_alloc, T, C>(
    slice: &[T],
    options: &CloneInOptions<'new_alloc, '_>,
    allocator: &'new_alloc Allocator,
) -> NonNull<[C]>
where
    T: CloneIn<'new_alloc, Cloned = C>,
{
    // Compile-time check that `T` and `C` have identical size and alignment - which they always will
    // with intended usage that `T` and `C` are same types, just with different lifetimes.
    // This guarantees that layout of clone is same as layout of `slice`,
    // so we can create `Layout` with `for_value`, which has no runtime checks.
    const {
        assert!(
            size_of::<C>() == size_of::<T>() && align_of::<C>() == align_of::<T>(),
            "Size and alignment of `T` and `<T as CloneIn>::Cloned` must be the same"
        );
    }

    let layout = Layout::for_value(slice);

    let dst_ptr = allocator.alloc_layout(layout).cast::<MaybeUninit<C>>().as_ptr();

    // SAFETY: We allocated space for `slice.len()` items of type `C`, starting at `dst_ptr`.
    // `MaybeUninit<C>` has the same layout as `C`, so this is a valid view of that
    // (still uninitialized) memory region as a slice of `slice.len()` elements.
    let dst = unsafe { slice::from_raw_parts_mut(dst_ptr, slice.len()) };

    // Clone each item of `slice` into `dst`.
    // `C` isn't `Drop`, and allocation is in the arena, so we don't need to worry about a panic
    // in the loop - can't lead to a memory leak.
    clone_between_slices(slice, dst, options, allocator);

    // `clone_between_slices` initialized every element of `dst`, so we can view it as `&mut [C]`,
    // reusing `dst`'s provenance rather than re-deriving a fresh slice from `dst_ptr`.
    // SAFETY: All `slice.len()` elements of `dst` were just initialized.
    let new_slice = unsafe { dst.assume_init_mut() };

    NonNull::from(new_slice)
}

/// Clone each item of `src` into `dst` (via [`CloneIn::clone_in_impl`]).
///
/// `src` and `dst` are expected to be the same length - only `src.len().min(dst.len())` items are cloned.
/// Callers pass equal-length slices, so on return every element of `dst` is initialized.
///
/// # Why an out-of-line function taking slices
///
/// The clone loop lives in this separate function, taking source and destination as slice *parameters*,
/// rather than being written inline in the callers. LLVM IR `noalias` is only emitted for reference-typed
/// function parameters (references created mid-function carry no aliasing information), and it survives
/// inlining as scoped-alias metadata - so this shape lets LLVM prove `src` and `dst` are disjoint.
///
/// For trivially-cloneable types, that collapses the loop to a single `memcpy`.
/// For types with real `CloneIn` impls, it enables vectorization without a runtime overlap check.
///
/// No drop guard is needed to guard against a panic mid-loop. `C` is never `Drop` (with intended
/// usage `C` is `T` with a different lifetime), and the destination is arena-allocated, so a panic
/// part-way through leaks nothing - see the callers' comments.
#[expect(clippy::inline_always)]
#[inline(always)] // To ensure compiler sees that `src.len()` and `dst.len()` are the same
fn clone_between_slices<'new_alloc, T, C>(
    src: &[T],
    dst: &mut [MaybeUninit<C>],
    options: &CloneInOptions<'new_alloc, '_>,
    allocator: &'new_alloc Allocator,
) where
    T: CloneIn<'new_alloc, Cloned = C>,
{
    for (src_item, dst_item) in src.iter().zip(dst.iter_mut()) {
        dst_item.write(src_item.clone_in_impl(options, allocator));
    }
}

impl<'new_alloc, K, V, CK, CV, S> CloneIn<'new_alloc> for HashMap<'_, K, V, S>
where
    K: CloneIn<'new_alloc, Cloned = CK>,
    V: CloneIn<'new_alloc, Cloned = CV>,
    CK: Hash + Eq,
    S: Default + BuildHasher,
{
    type Cloned = HashMap<'new_alloc, CK, CV, S>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        // Keys in original hash map are guaranteed to be unique.
        // Unfortunately, we have no static guarantee that `CloneIn` maintains that uniqueness
        // - original keys (`K`) are guaranteed unique, but cloned keys (`CK`) might not be.
        // If we did have that guarantee, we could use the faster `insert_unique_unchecked` here.
        // `hashbrown::HashMap` also has a faster cloning method in its `Clone` implementation,
        // but those APIs are not exposed, and `Clone` doesn't support custom allocators.
        // So sadly this is a lot slower than it could be, especially for `Copy` types.
        let mut cloned = HashMap::with_capacity_in(self.len(), allocator);
        for (key, value) in self {
            cloned.insert(
                key.clone_in_impl(options, allocator),
                value.clone_in_impl(options, allocator),
            );
        }
        cloned
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        // `(CK, CV)` is `(K, V)` with another lifetime, so it has the same layout
        hash_table_layout::<(K, V)>(self.len()).map_or(0, clone_in_alloc_size)
            + self
                .iter()
                .map(|(key, value)| key.clone_in_size(options) + value.clone_in_size(options))
                .sum::<usize>()
    }
}

impl<'new_alloc, T, C, S> CloneIn<'new_alloc> for HashSet<'_, T, S>
where
    T: CloneIn<'new_alloc, Cloned = C>,
    C: Hash + Eq,
    S: Default + BuildHasher,
{
    type Cloned = HashSet<'new_alloc, C, S>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        // Values in original hash set are guaranteed to be unique, but cloned values (`C`) might not be.
        // So can't use the faster `insert_unique_unchecked`. See comments on `HashMap` impl above.
        let mut cloned = HashSet::with_capacity_in(self.len(), allocator);
        for value in self {
            cloned.insert(value.clone_in_impl(options, allocator));
        }
        cloned
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        // `hashbrown::HashSet<T>` is a `hashbrown::HashMap<T, ()>`.
        // `C` is `T` with another lifetime, so it has the same layout.
        hash_table_layout::<(T, ())>(self.len()).map_or(0, clone_in_alloc_size)
            + self.iter().map(|value| value.clone_in_size(options)).sum::<usize>()
    }
}

/// Width of a group of control bytes in a `hashbrown` table, which depends on the target.
///
/// Mirrors the choice of `Group` in `hashbrown/src/control/group/mod.rs` (`hashbrown` 0.17.1).
/// On LoongArch, `hashbrown` uses 16-byte LSX groups only with its `nightly` feature.
/// This assumes that feature is off.
const HASHBROWN_GROUP_WIDTH: usize = cfg_select! {
    // SSE2
    all(
        target_feature = "sse2",
        any(target_arch = "x86", target_arch = "x86_64"),
        not(miri),
    ) => 16,
    // Neon
    all(
        target_arch = "aarch64",
        target_feature = "neon",
        target_endian = "little",
        not(miri),
    ) => 8,
    // Generic, with a `u64` group
    any(
        target_pointer_width = "64",
        target_arch = "aarch64",
        target_arch = "x86_64",
        target_arch = "wasm32",
    ) => 8,
    // Generic, with a `u32` group
    _ => 4,
};

/// Layout of the allocation which `with_capacity_in(len)` makes for a `hashbrown` table of `T`s,
/// or `None` if it makes no allocation, because `len` is 0.
///
/// The [`CloneIn`] impls of [`HashMap`] and [`HashSet`] insert `len` items into such a table.
/// That never makes it grow, even if the items' hashes collide, so this is its only allocation.
///
/// Mirrors `capacity_to_buckets` and `TableLayout::calculate_layout_for` in `hashbrown/src/raw.rs`
/// (`hashbrown` 0.17.1). The `hash_table_layout_matches_hashbrown` test checks that they agree.
///
/// `with_capacity_in(len)` does the same arithmetic with overflow checks, and panics if it
/// overflows. So if the arithmetic here overflows, the clone can't be made anyway.
//
// `#[inline(always)]` so that the `Layout`'s alignment is a constant in `clone_in_alloc_size`.
// That removes its branch on the alignment, and lets it round up without a division.
#[expect(clippy::inline_always)]
#[inline(always)]
fn hash_table_layout<T>(len: usize) -> Option<Layout> {
    if len == 0 {
        return None;
    }

    let size = size_of::<T>();
    let ctrl_align = max(align_of::<T>(), HASHBROWN_GROUP_WIDTH);

    let buckets = if len < 15 {
        // Small tables have 4, 8 or 16 buckets.
        // Small items get a larger minimum, so that the items take at least `ctrl_align` bytes.
        // `HASHBROWN_GROUP_WIDTH` and `size` are both constants, so most of this code is
        // const-folded away.
        let min_len = match (HASHBROWN_GROUP_WIDTH, size) {
            (16, 0..=1) => 14,
            (16, 2..=3) | (8, 0..=1) => 7,
            _ => 3,
        };

        let len = max(len, min_len);
        if len < 4 {
            4
        } else if len < 8 {
            8
        } else {
            16
        }
    } else {
        // Larger tables keep 1/8 of their buckets empty
        (len * 8 / 7).next_power_of_two()
    };

    // The items, then the control bytes, aligned on `ctrl_align`.
    // There is a control byte for each bucket, plus a group's width more,
    // so that a group can be read starting at any bucket.
    let ctrl_offset = round_up_to_alignment(size * buckets, ctrl_align);
    let alloc_size = ctrl_offset + buckets + HASHBROWN_GROUP_WIDTH;
    Some(Layout::from_size_align(alloc_size, ctrl_align).unwrap())
}

impl<'alloc, T, C> CloneIn<'alloc> for Cell<T>
where
    T: Copy + CloneIn<'alloc, Cloned = C>,
{
    type Cloned = Cell<C>;

    #[inline]
    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'alloc, '_>,
        allocator: &'alloc Allocator,
    ) -> Self::Cloned {
        Cell::new(self.get().clone_in_impl(options, allocator))
    }

    #[inline]
    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        self.get().clone_in_size(options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for &str {
    type Cloned = &'new_alloc str;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        options.shared_str(self).unwrap_or_else(|| allocator.alloc_str(self))
    }

    #[inline]
    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        if options.shared_str(self).is_some() {
            0
        } else {
            clone_in_alloc_size(Layout::for_value(self.as_bytes()))
        }
    }
}

/// Implement [`CloneIn`] for primitive types which are `Copy`.
macro_rules! impl_clone_in_for_primitives {
    ($($t:ty)*) => {
        $(
            impl<'alloc> CloneIn<'alloc> for $t {
                type Cloned = Self;
                #[inline(always)]
                fn clone_in_impl(&self, _options: &CloneInOptions<'alloc, '_>, _: &'alloc Allocator) -> Self {
                    *self
                }

                #[inline(always)]
                fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
                    0
                }
            }
        )*
    }
}

impl_clone_in_for_primitives! {
    () usize u8 u16 u32 u64 u128
    isize i8 i16 i32 i64 i128
    f32 f64
    bool char
}

/// Implement [`CloneIn`] for a tuple.
///
/// Takes the tuple's type params, each followed by its index in the tuple.
/// e.g. `impl_clone_in_for_tuple!(A 0, B 1)` implements `CloneIn` for `(A, B)`.
macro_rules! impl_clone_in_for_tuple {
    ($($T:ident $index:tt),+) => {
        impl<'new_alloc, $($T),+> CloneIn<'new_alloc> for ($($T,)+)
        where
            $($T: CloneIn<'new_alloc>,)+
        {
            type Cloned = ($($T::Cloned,)+);

            #[inline]
            fn clone_in_impl(
                &self,
                options: &CloneInOptions<'new_alloc, '_>,
                allocator: &'new_alloc Allocator,
            ) -> Self::Cloned {
                ($(self.$index.clone_in_impl(options, allocator),)+)
            }

            #[inline]
            fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
                0 $(+ self.$index.clone_in_size(options))+
            }
        }
    };
}

// Up to 12 elements, same as std's impls of `Clone`, `PartialEq`, `Debug` etc for tuples
impl_clone_in_for_tuple!(A 0);
impl_clone_in_for_tuple!(A 0, B 1);
impl_clone_in_for_tuple!(A 0, B 1, C 2);
impl_clone_in_for_tuple!(A 0, B 1, C 2, D 3);
impl_clone_in_for_tuple!(A 0, B 1, C 2, D 3, E 4);
impl_clone_in_for_tuple!(A 0, B 1, C 2, D 3, E 4, F 5);
impl_clone_in_for_tuple!(A 0, B 1, C 2, D 3, E 4, F 5, G 6);
impl_clone_in_for_tuple!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7);
impl_clone_in_for_tuple!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8);
impl_clone_in_for_tuple!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9);
impl_clone_in_for_tuple!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10);
impl_clone_in_for_tuple!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11);

#[cfg(test)]
mod test {
    use std::{alloc::Layout, any::type_name, hash::Hash};

    use super::{
        Allocator, CloneIn, CloneInOptions, CloneInSemanticIds, HashMap, HashSet, Vec,
        clone_in_alloc_size, hash_table_layout,
    };

    #[test]
    fn clone_in_boxed_slice() {
        let allocator = Allocator::default();
        let allocator = &allocator;

        let mut original = Vec::from_iter_in([1, 2, 3], &allocator).into_boxed_slice();

        let cloned = original.clone_in(allocator);
        let cloned2 = original.clone_in_with_semantic_ids(allocator);
        original[1] = 4;

        assert_eq!(original.as_ref(), &[1, 4, 3]);
        assert_eq!(cloned.as_ref(), &[1, 2, 3]);
        assert_eq!(cloned2.as_ref(), &[1, 2, 3]);
    }

    #[test]
    fn clone_in_empty_boxed_slice() {
        let allocator = Allocator::default();
        let allocator = &allocator;

        // Exercises the zero-sized `alloc_layout` path in `clone_slice_in`
        let original = Vec::<u32>::new_in(&allocator).into_boxed_slice();

        let cloned = original.clone_in(allocator);
        let cloned2 = original.clone_in_with_semantic_ids(allocator);

        assert_eq!(cloned.as_ref(), &[] as &[u32]);
        assert_eq!(cloned2.as_ref(), &[] as &[u32]);
    }

    #[test]
    fn clone_in_vec() {
        let allocator = Allocator::default();
        let allocator = &allocator;

        let mut original = Vec::with_capacity_in(8, &allocator);
        original.extend_from_slice(&[1, 2, 3]);

        let cloned = original.clone_in(allocator);
        let cloned2 = original.clone_in_with_semantic_ids(allocator);
        original[1] = 4;

        assert_eq!(original.as_slice(), &[1, 4, 3]);
        assert_eq!(cloned.as_slice(), &[1, 2, 3]);
        assert_eq!(cloned.capacity(), 3);
        assert_eq!(cloned2.as_slice(), &[1, 2, 3]);
        assert_eq!(cloned2.capacity(), 3);
    }

    #[test]
    fn clone_in_empty_vec() {
        let allocator = Allocator::default();
        let allocator = &allocator;

        // Exercises the `slice.is_empty()` short-circuit to `Vec::new_in`
        let original = Vec::<u32>::new_in(&allocator);

        let cloned = original.clone_in(allocator);
        let cloned2 = original.clone_in_with_semantic_ids(allocator);

        assert_eq!(cloned.as_slice(), &[] as &[u32]);
        assert_eq!(cloned.capacity(), 0);
        assert_eq!(cloned2.as_slice(), &[] as &[u32]);
        assert_eq!(cloned2.capacity(), 0);
    }

    #[test]
    fn clone_in_hash_map() {
        let allocator = Allocator::default();

        let mut original: HashMap<'_, &str, &str> = HashMap::with_capacity_in(8, &allocator);
        original.extend(&[("x", "xx"), ("y", "yy"), ("z", "zz")]);

        let cloned = original.clone_in(&allocator);
        let cloned2 = original.clone_in_with_semantic_ids(&allocator);
        *original.get_mut("y").unwrap() = "changed";

        let mut original_as_vec = original.iter().collect::<std::vec::Vec<_>>();
        original_as_vec.sort_unstable();
        assert_eq!(original_as_vec, &[(&"x", &"xx"), (&"y", &"changed"), (&"z", &"zz")]);

        assert_eq!(cloned.capacity(), 3);
        let mut cloned_as_vec = cloned.iter().collect::<std::vec::Vec<_>>();
        cloned_as_vec.sort_unstable();
        assert_eq!(cloned_as_vec, &[(&"x", &"xx"), (&"y", &"yy"), (&"z", &"zz")]);

        assert_eq!(cloned2.capacity(), 3);
        let mut cloned2_as_vec = cloned2.iter().collect::<std::vec::Vec<_>>();
        cloned2_as_vec.sort_unstable();
        assert_eq!(cloned2_as_vec, &[(&"x", &"xx"), (&"y", &"yy"), (&"z", &"zz")]);
    }

    #[test]
    fn clone_in_hash_set() {
        let allocator = Allocator::default();

        let mut original: HashSet<'_, &str> = HashSet::with_capacity_in(8, &allocator);
        original.extend(["x", "y", "z"]);

        let cloned = original.clone_in(&allocator);
        let cloned2 = original.clone_in_with_semantic_ids(&allocator);
        original.remove("y");
        original.insert("w");

        let mut original_as_vec = original.iter().collect::<std::vec::Vec<_>>();
        original_as_vec.sort_unstable();
        assert_eq!(original_as_vec, &[&"w", &"x", &"z"]);

        assert_eq!(cloned.capacity(), 3);
        let mut cloned_as_vec = cloned.iter().collect::<std::vec::Vec<_>>();
        cloned_as_vec.sort_unstable();
        assert_eq!(cloned_as_vec, &[&"x", &"y", &"z"]);

        assert_eq!(cloned2.capacity(), 3);
        let mut cloned2_as_vec = cloned2.iter().collect::<std::vec::Vec<_>>();
        cloned2_as_vec.sort_unstable();
        assert_eq!(cloned2_as_vec, &[&"x", &"y", &"z"]);
    }

    #[test]
    fn clone_in_tuple() {
        let allocator = Allocator::default();
        let allocator = &allocator;

        let mut original = (1u32, "x", Vec::from_iter_in([1, 2, 3], &allocator));

        let cloned = original.clone_in(allocator);
        let cloned2 = original.clone_in_with_semantic_ids(allocator);
        original.2[1] = 4;

        assert_eq!((original.0, original.1, original.2.as_slice()), (1, "x", &[1, 4, 3][..]));
        assert_eq!((cloned.0, cloned.1, cloned.2.as_slice()), (1, "x", &[1, 2, 3][..]));
        assert_eq!((cloned2.0, cloned2.1, cloned2.2.as_slice()), (1, "x", &[1, 2, 3][..]));
    }

    #[test]
    fn clone_in_tuple_lengths() {
        let allocator = Allocator::default();
        let allocator = &allocator;

        let () = ().clone_in(allocator);

        assert_eq!((1u8,).clone_in(allocator), (1,));

        // Different type for each element checks each type param is paired with the right index
        let original = (0u8, 1u16, 2u32, 3u64, 4u128, 5usize, 6i8, 7i16, 8i32, 9i64, 10i128, 'x');
        assert_eq!(original.clone_in(allocator), original);
    }

    /// Tuple's `clone_in_size` counts what each of its elements allocates.
    #[test]
    fn clone_in_size_tuple() {
        let allocator = Allocator::default();
        let original = (1u32, "x", Vec::from_iter_in([1u32, 2, 3], &&allocator));

        // The `Vec`'s items, and a copy of the string
        let options = CloneInOptions::new(CloneInSemanticIds::Without);
        let size = original.clone_in_size(&options);
        let str_data_size = align_of::<usize>(); // Because the string is 1 byte
        assert_eq!(size, clone_in_alloc_size(Layout::new::<[u32; 3]>()) + str_data_size);

        let new_allocator = Allocator::with_capacity(size);
        original.clone_in_with_options(&options, &new_allocator);
        assert!(new_allocator.used_bytes() <= size);
    }

    /// Numbers of items to check the size of `hashbrown` tables for.
    ///
    /// 0 to 64 covers small tables and the first few growths. A table of `B` buckets holds
    /// `B / 8 * 7` items, so 112 and 896 items fill tables of 128 and 1024 buckets,
    /// and 113 and 897 items need tables twice that size.
    fn hash_table_lens() -> impl Iterator<Item = usize> {
        (0..=64).chain([112, 113, 896, 897])
    }

    /// Assert that [`hash_table_layout`] gives the size of the table which
    /// `HashMap::with_capacity_in` allocates for items of `(K, V)`.
    fn assert_hash_map_table_size<K: Eq + Hash, V>() {
        let allocator = Allocator::default();
        for len in hash_table_lens() {
            let map: HashMap<'_, K, V> = HashMap::with_capacity_in(len, &allocator);
            let size = hash_table_layout::<(K, V)>(len).map_or(0, |layout| layout.size());
            assert_eq!(map.allocation_size(), size, "{} items of {}", len, type_name::<(K, V)>());
        }
    }

    /// Assert that [`hash_table_layout`] gives the size of the table which
    /// `HashSet::with_capacity_in` allocates for items of `T`.
    fn assert_hash_set_table_size<T: Eq + Hash>() {
        let allocator = Allocator::default();
        for len in hash_table_lens() {
            let set: HashSet<'_, T> = HashSet::with_capacity_in(len, &allocator);
            let size = hash_table_layout::<(T, ())>(len).map_or(0, |layout| layout.size());
            assert_eq!(set.allocation_size(), size, "{} items of {}", len, type_name::<T>());
        }
    }

    /// [`hash_table_layout`] agrees with `hashbrown` on the size of its tables.
    #[test]
    fn hash_table_layout_matches_hashbrown() {
        /// Aligned on more than any group's width.
        #[derive(PartialEq, Eq, Hash)]
        #[repr(align(32))]
        struct Align32(u8);

        // Items of 0 to 3 bytes, which small tables give more buckets on some targets
        assert_hash_map_table_size::<(), ()>();
        assert_hash_map_table_size::<u8, ()>();
        assert_hash_map_table_size::<u8, u8>();
        assert_hash_map_table_size::<[u8; 3], ()>();
        // Larger items, with alignment below, at and above the group's width
        assert_hash_map_table_size::<u32, u32>();
        assert_hash_map_table_size::<u32, u64>();
        assert_hash_map_table_size::<u64, [u64; 2]>();
        assert_hash_map_table_size::<u128, u64>();
        assert_hash_map_table_size::<Align32, ()>();

        assert_hash_set_table_size::<u8>();
        assert_hash_set_table_size::<u32>();
    }

    /// `HashMap::clone_in_size` counts the clone's table and the keys and values it copies.
    #[test]
    fn clone_in_size_hash_map() {
        let source = String::from("x y z");
        let allocator = Allocator::default();
        // More capacity than the clone gets
        let mut original: HashMap<'_, &str, u32> = HashMap::with_capacity_in(100, &allocator);
        original.extend([(&source[..1], 1), (&source[2..3], 2), (&source[4..], 3)]);

        // A table for 3 items, and a copy of each key
        let len = original.len();
        let table_size = clone_in_alloc_size(hash_table_layout::<(&str, u32)>(len).unwrap());
        let options = CloneInOptions::new(CloneInSemanticIds::Without);
        let size = original.clone_in_size(&options);
        let str_data_size = align_of::<usize>(); // Because the strings are all 1 byte
        assert_eq!(size, table_size + len * str_data_size);

        let new_allocator = Allocator::with_capacity(size);
        let cloned = original.clone_in_with_options(&options, &new_allocator);
        assert_eq!(cloned.len(), len);
        assert!(new_allocator.used_bytes() <= size);

        // Keys inside a shared source text aren't copied
        let options = options.share_source_uncloned(&source);
        assert_eq!(original.clone_in_size(&options), table_size);

        // An empty map's clone allocates nothing
        let empty: HashMap<'_, &str, u32> = HashMap::with_capacity_in(100, &allocator);
        assert_eq!(empty.clone_in_size(&options), 0);
        let new_allocator = Allocator::default();
        empty.clone_in_with_options(&options, &new_allocator);
        assert_eq!(new_allocator.used_bytes(), 0);
    }

    /// `HashSet::clone_in_size` counts the clone's table and the items it copies.
    #[test]
    fn clone_in_size_hash_set() {
        let source = String::from("x y z");
        let allocator = Allocator::default();
        // More capacity than the clone gets
        let mut original: HashSet<'_, &str> = HashSet::with_capacity_in(100, &allocator);
        original.extend([&source[..1], &source[2..3], &source[4..]]);

        // A table for 3 items, and a copy of each item
        let len = original.len();
        let table_size = clone_in_alloc_size(hash_table_layout::<(&str, ())>(len).unwrap());
        let options = CloneInOptions::new(CloneInSemanticIds::Without);
        let size = original.clone_in_size(&options);
        let str_data_size = align_of::<usize>(); // Because the strings are all 1 byte
        assert_eq!(size, table_size + len * str_data_size);

        let new_allocator = Allocator::with_capacity(size);
        let cloned = original.clone_in_with_options(&options, &new_allocator);
        assert_eq!(cloned.len(), len);
        assert!(new_allocator.used_bytes() <= size);

        // Items inside a shared source text aren't copied
        let options = options.share_source_uncloned(&source);
        assert_eq!(original.clone_in_size(&options), table_size);
    }

    /// Size of a `Vec` of `n` `&str`s, plus each string, rounded up as `clone_in_size` counts them.
    fn vec_of_strs_size(n: usize, strs: &[&str]) -> usize {
        n * size_of::<&str>()
            + strs.iter().map(|s| s.len().next_multiple_of(align_of::<usize>())).sum::<usize>()
    }

    #[test]
    fn clone_in_with_options_copies_every_string() {
        let source = String::from("let foo = bar;");
        let allocator = Allocator::default();
        let original = Vec::from_iter_in([&source[4..7], &source[10..]], &&allocator);

        let options = CloneInOptions::new(CloneInSemanticIds::Without);
        let size = original.clone_in_size(&options);
        assert_eq!(size, vec_of_strs_size(2, &["foo", "bar;"]));

        let new_allocator = Allocator::with_capacity(size);
        let cloned = original.clone_in_with_options(&options, &new_allocator);
        drop(allocator);
        drop(source);

        assert_eq!(cloned.as_slice(), &["foo", "bar;"]);
        assert!(new_allocator.used_bytes() <= size);
    }

    #[test]
    fn clone_in_share_source_cloned() {
        let source = String::from("let foo = bar;");
        let other = String::from("baz");
        let allocator = Allocator::default();
        let original = Vec::from_iter_in(
            [&source[4..7], other.as_str(), &source[10..], &source[..]],
            &&allocator,
        );

        let options = CloneInOptions::new(CloneInSemanticIds::Without);
        let size = original.clone_in_size(&options.share_source_uncloned(&source))
            + source.as_str().clone_in_size(&options);
        // The `Vec`'s items, one copy of `source`, and a copy of `other`
        assert_eq!(size, vec_of_strs_size(4, &["baz", &source]));

        let new_allocator = Allocator::with_capacity(size);
        let options = options.share_source_cloned(&source, &new_allocator);
        let cloned = original.clone_in_with_options(&options, &new_allocator);
        // The clone doesn't borrow from `source`, `other` or `allocator`
        drop(allocator);
        drop(source);
        drop(other);

        assert_eq!(cloned.as_slice(), &["foo", "baz", "bar;", "let foo = bar;"]);
        assert!(new_allocator.used_bytes() <= size);
        // Strings inside `source` are slices of the copy, at the same offsets
        let copy = cloned[3];
        assert_eq!(cloned[0].as_ptr(), copy[4..].as_ptr());
        assert_eq!(cloned[2].as_ptr(), copy[10..].as_ptr());
        // A string outside `source` is copied on its own
        assert!(!copy.as_bytes().as_ptr_range().contains(&cloned[1].as_ptr()));
    }

    #[test]
    fn clone_in_share_source_uncloned() {
        // Like text which the caller parsed in place, and keeps
        let source = String::from("let foo = bar;");
        let allocator = Allocator::default();
        let original = Vec::from_iter_in([&source[4..7], &source[10..]], &&allocator);

        let options =
            CloneInOptions::new(CloneInSemanticIds::Without).share_source_uncloned(&source);
        let size = original.clone_in_size(&options);
        // No strings are copied
        assert_eq!(size, vec_of_strs_size(2, &[]));

        let new_allocator = Allocator::with_capacity(size);
        let cloned = original.clone_in_with_options(&options, &new_allocator);
        drop(allocator);

        assert_eq!(cloned.as_slice(), &["foo", "bar;"]);
        assert_eq!(cloned[0].as_ptr(), source[4..].as_ptr());
        assert_eq!(cloned[1].as_ptr(), source[10..].as_ptr());
        assert!(new_allocator.used_bytes() <= size);

        // A clone of the clone, sharing the same text, still copies no strings
        assert_eq!(cloned.clone_in_size(&options), size);
        let allocator2 = Allocator::with_capacity(size);
        let cloned2 = cloned.clone_in_with_options(&options, &allocator2);
        assert_eq!(cloned2[0].as_ptr(), source[4..].as_ptr());
        assert_eq!(cloned2[1].as_ptr(), source[10..].as_ptr());
    }

    #[test]
    fn clone_in_share_source_in_same_arena() {
        let allocator = Allocator::default();
        let source = allocator.alloc_str("let foo = bar;");
        let original = Vec::from_iter_in([&source[4..7], &source[10..]], &&allocator);

        let used = allocator.used_bytes();
        let options =
            CloneInOptions::new(CloneInSemanticIds::Without).share_source_uncloned(source);
        let cloned = original.clone_in_with_options(&options, &allocator);

        // The strings are the same slices, and only the `Vec` was allocated
        assert_eq!(cloned[0].as_ptr(), original[0].as_ptr());
        assert_eq!(cloned[1].as_ptr(), original[1].as_ptr());
        assert_eq!(allocator.used_bytes() - used, 2 * size_of::<&str>());
    }

    #[test]
    fn clone_in_share_source_copies_strings_not_inside_it() {
        let text = String::from("let foo = bar;");
        let allocator = Allocator::default();
        // Before `from`, inside it, crossing its end, and after it
        let original =
            Vec::from_iter_in([&text[..3], &text[4..7], &text[6..10], &text[10..]], &&allocator);

        let from = &text[4..8];
        let options = CloneInOptions::new(CloneInSemanticIds::Without);
        let size = original.clone_in_size(&options.share_source_uncloned(from))
            + from.clone_in_size(&options);
        assert_eq!(size, vec_of_strs_size(4, &["let", "o = ", "bar;", from]));

        let new_allocator = Allocator::with_capacity(size);
        let options = options.share_source_cloned(from, &new_allocator);
        let cloned = original.clone_in_with_options(&options, &new_allocator);
        assert_eq!(cloned.as_slice(), &["let", "foo", "o = ", "bar;"]);
        assert!(new_allocator.used_bytes() <= size);
        // Only `foo` is a slice of the copy of `from`, at offset 0
        let shared = options.shared_str(from).unwrap();
        assert_eq!(cloned[1].as_ptr(), shared.as_ptr());
        for s in [cloned[0], cloned[2], cloned[3]] {
            assert!(!shared.as_bytes().as_ptr_range().contains(&s.as_ptr()));
        }
    }

    #[test]
    fn clone_in_share_source_keeps_multi_byte_chars() {
        let text = String::from("x = '\u{e9}\u{1f600}';");
        let allocator = Allocator::default();
        let original = Vec::from_iter_in([&text[5..7], &text[7..11], &text[4..12]], &&allocator);

        let options = CloneInOptions::new(CloneInSemanticIds::Without).share_source_uncloned(&text);
        assert_eq!(original.clone_in_size(&options), vec_of_strs_size(3, &[]));
        let new_allocator = Allocator::default();
        let options = options.share_source_cloned(&text, &new_allocator);
        let cloned = original.clone_in_with_options(&options, &new_allocator);
        assert_eq!(cloned.as_slice(), &["\u{e9}", "\u{1f600}", "'\u{e9}\u{1f600}'"]);
    }
}
