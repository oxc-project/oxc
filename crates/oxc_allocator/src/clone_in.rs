use std::{
    alloc::Layout,
    cell::Cell,
    hash::{BuildHasher, Hash},
    mem::MaybeUninit,
    ptr::NonNull,
    slice,
};

use crate::{Allocator, Box, HashMap, Vec};

/// Option to pass to [`CloneIn::clone_in_impl`] to determine how to clone semantic IDs.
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

/// Options to pass to [`CloneIn::clone_in_impl`] and [`CloneInSize::clone_in_size_impl`].
#[derive(Clone, Copy)]
pub struct CloneInOptions<'a> {
    /// How to clone semantic IDs.
    pub semantic_ids: CloneInSemanticIds,
    /// Source text which strings lying inside it are cloned as slices of. See [`copy_source`].
    ///
    /// [`copy_source`]: Self::copy_source
    source: Option<CloneInSource<'a>>,
}

/// Source text which a clone shares. See [`CloneInOptions::copy_source`].
#[derive(Clone, Copy)]
struct CloneInSource<'a> {
    /// Address of the start of the source text which strings being cloned lie inside.
    from_addr: usize,
    /// Text with the same contents as that source text.
    /// A string being cloned which lies inside the source text is cloned as the slice of `to`
    /// at the same offset.
    ///
    /// In options passed to [`CloneIn::clone_in_with_options`] and [`CloneInSize::clone_in_size`],
    /// this is the source text itself. [`CloneIn::clone_in_with_options`] copies it into the new
    /// arena and clones with options where this is that copy.
    to: &'a str,
}

impl<'a> CloneInOptions<'a> {
    /// Options which clone semantic IDs as `semantic_ids` says, and copy every string.
    #[inline]
    pub const fn new(semantic_ids: CloneInSemanticIds) -> Self {
        Self { semantic_ids, source: None }
    }

    /// Copy `source` into the new arena once, and clone every string which lies inside `source`
    /// as a slice of that copy, instead of copying each string separately.
    ///
    /// Pass the source text which strings of the value being cloned are slices of.
    /// For an AST, that is `Program::source_text`: the parser copies the source text into its
    /// arena, and keeps most strings as slices of that copy. The clone does not borrow from the
    /// original arena, so that can be dropped while the clone is still in use.
    ///
    /// [`CloneIn::clone_in_with_options`] makes the copy, and [`CloneInSize::clone_in_size`] counts it.
    /// [`CloneIn::clone_in_impl`] and [`CloneInSize::clone_in_size_impl`] don't. With these options,
    /// `clone_in_impl` clones strings inside `source` as slices of `source` itself.
    #[inline]
    #[must_use]
    pub fn copy_source(self, source: &'a str) -> Self {
        let source = CloneInSource { from_addr: source.as_ptr().addr(), to: source };
        Self { semantic_ids: self.semantic_ids, source: Some(source) }
    }

    /// The clone of `s`, as a slice of the source text the clone shares, if `s` lies inside
    /// the source text.
    #[inline]
    pub fn shared_str(&self, s: &str) -> Option<&'a str> {
        let source = self.source?;
        let offset = s.as_ptr().addr().checked_sub(source.from_addr)?;
        // `to` has the same contents as the source text, so this checks `s` lies inside it,
        // and the slice at the same offset is on the same `char` boundaries
        source.to.get(offset..offset.checked_add(s.len())?)
    }

    /// The clone of `bytes`, as a slice of the source text the clone shares, if `bytes` lies inside
    /// the source text.
    #[inline]
    pub fn shared_bytes(&self, bytes: &[u8]) -> Option<&'a [u8]> {
        let source = self.source?;
        let offset = bytes.as_ptr().addr().checked_sub(source.from_addr)?;
        source.to.as_bytes().get(offset..offset.checked_add(bytes.len())?)
    }

    /// Size of the copy of the source text which [`CloneIn::clone_in_with_options`] makes.
    #[inline]
    fn source_copy_size(&self) -> usize {
        self.source.map_or(0, |source| clone_in_alloc_size(Layout::for_value(source.to.as_bytes())))
    }

    /// Options for cloning into `allocator`, with the source text copied into it.
    #[inline]
    fn copy_source_into<'new_alloc>(
        &self,
        allocator: &'new_alloc Allocator,
    ) -> CloneInOptions<'new_alloc> {
        let source = self.source.map(|source| CloneInSource {
            from_addr: source.from_addr,
            to: allocator.alloc_str(source.to),
        });
        CloneInOptions { semantic_ids: self.semantic_ids, source }
    }
}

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
///         options: &CloneInOptions<'new_alloc>,
///         allocator: &'new_alloc Allocator,
///     ) -> Self::Cloned {
///         Struct {
///             a: self.a.clone_in_impl(options, allocator),
///             b: self.b.clone_in_impl(options, allocator),
///         }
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
        self.clone_in_impl(&CloneInOptions::new(CloneInSemanticIds::Without), allocator)
    }

    /// Almost identical as `clone_in`, but for some special type, it will also clone the semantic ids.
    /// Please use this method only if you make sure semantic info is synced with the ast node.
    // `#[inline(always)]` because it just delegates to `clone_in_impl`.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn clone_in_with_semantic_ids(&self, allocator: &'new_alloc Allocator) -> Self::Cloned {
        self.clone_in_impl(&CloneInOptions::new(CloneInSemanticIds::With), allocator)
    }

    /// Clone `self` into `allocator` with the given `options`.
    ///
    /// With [`CloneInOptions::copy_source`], first copies the source text into `allocator`.
    /// The clone doesn't borrow from `options`.
    #[inline]
    fn clone_in_with_options(
        &self,
        options: &CloneInOptions<'_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        self.clone_in_impl(&options.copy_source_into(allocator), allocator)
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
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned;
}

/// Size of the arena space which cloning a value with [`CloneIn`] uses.
///
/// Every allocation counts as its size rounded up to 8 bytes, plus the extra alignment it can need
/// above 8. That is never less than the space the allocations take, in whatever order they are made,
/// so an arena created with [`Allocator::with_exact_capacity`] of this size holds the clone without
/// growing. The only overestimate is padding after strings whose length isn't a multiple of 8.
///
/// It is implemented by the `CloneIn` derive, and by hand for types with a hand-written `CloneIn`.
pub trait CloneInSize {
    /// Size of the arena space which [`CloneIn::clone_in_with_options`] uses to clone `self`
    /// with `options`. This includes the copy of the source text [`CloneInOptions::copy_source`] makes.
    #[inline]
    fn clone_in_size(&self, options: &CloneInOptions<'_>) -> usize {
        options.source_copy_size() + self.clone_in_size_impl(options)
    }

    /// Size of the arena space which [`CloneIn::clone_in_impl`] uses to clone `self` with `options`.
    ///
    /// This is the method that implementors provide. It mirrors `clone_in_impl`, so implementations
    /// call it, not [`clone_in_size`], for the values `clone_in_impl` clones.
    ///
    /// [`clone_in_size`]: CloneInSize::clone_in_size
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize;
}

/// Upper bound of the arena space one allocation of `layout` uses. See [`CloneInSize`].
#[inline]
const fn clone_in_alloc_size(layout: Layout) -> usize {
    layout.size().next_multiple_of(8) + layout.align().saturating_sub(8)
}

impl<'alloc, T, C> CloneIn<'alloc> for Option<T>
where
    T: CloneIn<'alloc, Cloned = C>,
{
    type Cloned = Option<C>;

    #[inline]
    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'alloc>,
        allocator: &'alloc Allocator,
    ) -> Self::Cloned {
        self.as_ref().map(|it| it.clone_in_impl(options, allocator))
    }
}

impl<T: CloneInSize> CloneInSize for Option<T> {
    #[inline]
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        self.as_ref().map_or(0, |it| it.clone_in_size_impl(options))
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
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Box::new_in(self.as_ref().clone_in_impl(options, allocator), &allocator)
    }
}

impl<T: CloneInSize> CloneInSize for Box<'_, T> {
    #[inline]
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        clone_in_alloc_size(Layout::new::<T>()) + self.as_ref().clone_in_size_impl(options)
    }
}

impl<'new_alloc, T, C> CloneIn<'new_alloc> for Box<'_, [T]>
where
    T: CloneIn<'new_alloc, Cloned = C>,
{
    type Cloned = Box<'new_alloc, [C]>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        let ptr = clone_slice_in(self.as_ref(), options, allocator);

        // SAFETY: `ptr` points to the cloned `[C]`, allocated in `allocator`'s arena.
        // The returned `Box`'s lifetime matches the `Allocator` the data was allocated in.
        unsafe { Box::from_non_null(ptr) }
    }
}

impl<T: CloneInSize> CloneInSize for Box<'_, [T]> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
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
        options: &CloneInOptions<'new_alloc>,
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
}

impl<T: CloneInSize> CloneInSize for Vec<'_, T> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        // Matches the empty `Vec` short-circuit in `CloneIn`, which makes no allocation.
        if self.is_empty() { 0 } else { clone_slice_in_size(self.as_slice(), options) }
    }
}

/// [`CloneInSize`] of the allocation `clone_slice_in` makes for `slice`, and of its items.
#[inline]
fn clone_slice_in_size<T: CloneInSize>(slice: &[T], options: &CloneInOptions<'_>) -> usize {
    clone_in_alloc_size(Layout::for_value(slice))
        + slice.iter().map(|item| item.clone_in_size_impl(options)).sum::<usize>()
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
    options: &CloneInOptions<'new_alloc>,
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
    options: &CloneInOptions<'new_alloc>,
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
        options: &CloneInOptions<'new_alloc>,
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
}

impl<'alloc, T, C> CloneIn<'alloc> for Cell<T>
where
    T: Copy + CloneIn<'alloc, Cloned = C>,
{
    type Cloned = Cell<C>;

    #[inline]
    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'alloc>,
        allocator: &'alloc Allocator,
    ) -> Self::Cloned {
        Cell::new(self.get().clone_in_impl(options, allocator))
    }
}

impl<T: Copy + CloneInSize> CloneInSize for Cell<T> {
    #[inline]
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        self.get().clone_in_size_impl(options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for &str {
    type Cloned = &'new_alloc str;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        options.shared_str(self).unwrap_or_else(|| allocator.alloc_str(self))
    }
}

impl CloneInSize for &str {
    #[inline]
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        if options.shared_str(self).is_some() {
            0
        } else {
            clone_in_alloc_size(Layout::for_value(self.as_bytes()))
        }
    }
}

macro_rules! impl_clone_in {
    ($($t:ty)*) => {
        $(
            impl<'alloc> CloneIn<'alloc> for $t {
                type Cloned = Self;
                #[inline(always)]
                fn clone_in_impl(&self, _options: &CloneInOptions<'alloc>, _: &'alloc Allocator) -> Self {
                    *self
                }
            }

            impl CloneInSize for $t {
                #[inline(always)]
                fn clone_in_size_impl(&self, _options: &CloneInOptions<'_>) -> usize {
                    0
                }
            }
        )*
    }
}

impl_clone_in! {
    usize u8 u16 u32 u64 u128
    isize i8 i16 i32 i64 i128
    f32 f64
    bool char
}

#[cfg(test)]
mod test {
    use super::{
        Allocator, CloneIn, CloneInOptions, CloneInSemanticIds, CloneInSize, HashMap, Vec,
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
    fn clone_in_copy_source() {
        let source = String::from("let foo = bar;");
        let other = String::from("baz");
        let allocator = Allocator::default();
        let original = Vec::from_iter_in(
            [&source[4..7], other.as_str(), &source[10..], &source[..]],
            &&allocator,
        );

        let options = CloneInOptions::new(CloneInSemanticIds::Without).copy_source(&source);
        let size = original.clone_in_size(&options);
        // The `Vec`'s items, one copy of `source`, and a copy of `other`, each rounded up to 8 bytes
        assert_eq!(size, 4 * size_of::<&str>() + 16 + 8);

        let new_allocator = Allocator::with_exact_capacity(size);
        let capacity = new_allocator.capacity();
        let cloned = original.clone_in_with_options(&options, &new_allocator);
        // The clone doesn't borrow from `source`, `other` or `allocator`
        drop(allocator);
        drop(source);
        drop(other);

        assert_eq!(cloned.as_slice(), &["foo", "baz", "bar;", "let foo = bar;"]);
        assert_eq!(new_allocator.capacity(), capacity);
        assert!(new_allocator.used_bytes() <= size);

        // Strings inside `source` are slices of one copy of it, at the same offsets
        let copy = cloned[3];
        assert_eq!(cloned[0].as_ptr(), copy[4..].as_ptr());
        assert_eq!(cloned[2].as_ptr(), copy[10..].as_ptr());
        // A string outside `source` is copied on its own
        assert!(!copy.as_bytes().as_ptr_range().contains(&cloned[1].as_ptr()));
    }
}
