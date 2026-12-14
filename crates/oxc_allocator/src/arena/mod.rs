//! Arena allocator.
//!
//! The files in this directory were originally derived from `bumpalo` at commit
//! a47f6d6b7b5fee9c99a285f0de80257a0a982ef3 (2 commits after 3.20.2 release).
//! Changes have been made since.

#![expect(clippy::inline_always, clippy::undocumented_unsafe_blocks)]

use std::{
    alloc::{GlobalAlloc, Layout},
    cell::Cell,
    fmt::{self, Debug},
    ptr::NonNull,
    sync::atomic::AtomicBool,
};

#[cfg(all(feature = "track_allocations", not(feature = "disable_track_allocations")))]
use crate::tracking::AllocationStats;

mod alloc;
mod alloc_impl;
mod bumpalo_alloc;
mod chunks;
mod create;
mod drop;
mod utils;

#[cfg(feature = "testing")]
pub use bumpalo_alloc::AllocErr;
use create::{DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER, MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER};

#[cfg(all(feature = "fixed_size", target_pointer_width = "64", target_endian = "little"))]
#[cfg_attr(not(feature = "testing"), expect(clippy::redundant_pub_crate))]
pub(crate) mod fixed_size;

#[cfg(all(feature = "fixed_size", target_pointer_width = "64", target_endian = "little"))]
mod from_raw_parts;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_alloc;

/// An arena to allocate into.
///
/// # No `Drop`s
///
/// Objects that are allocated will never have their [`Drop`] implementation called - unless you do it manually
/// yourself. This makes it relatively easy to leak memory or other resources.
///
/// If you have a type which internally manages
///
/// * an allocation from the global heap (e.g. [`Vec<T>`]),
/// * open file descriptors (e.g. [`std::fs::File`]), or
/// * any other resource that must be cleaned up (e.g. an `mmap`)
///
/// and relies on its `Drop` implementation to clean up the internal resource, then if you allocate that
/// type with an `Arena`, you need to find a new way to clean up after it yourself.
///
/// Potential solutions are:
///
/// * Using [`oxc_allocator::Box::new_in`] instead of [`Arena::alloc`], that will drop wrapped values similarly
///   to [`std::boxed::Box`]. This is often the easiest solution.
///
/// * Calling `drop_in_place` or using [`std::mem::ManuallyDrop`] to manually drop these types.
///
/// * Using [`oxc_allocator::Vec`] instead of [`std::vec::Vec`].
///
/// * Avoiding allocating these problematic types within an `Arena`.
///
/// Note that not calling `Drop` is memory safe! Destructors are never guaranteed to run in Rust, you can't rely
/// on them for enforcing memory safety.
///
/// # Example
///
/// ```
/// # use oxc_allocator::arena::Arena;
///
/// // Create a new arena.
/// let arena = Arena::new();
///
/// // Allocate values into the arena.
/// let forty_two = arena.alloc(42);
/// assert_eq!(*forty_two, 42);
///
/// // Mutable references are returned from allocation.
/// let mut n = arena.alloc(123u64);
/// *n = 456;
/// ```
///
/// # Allocation Methods Come in Many Flavors
///
/// There are various allocation methods on [`Arena`], the simplest being [`alloc`]. The others exist to
/// satisfy some combination of fallible allocation and initialization. The allocation methods are summarized
/// in the following table:
///
/// <table>
///   <thead>
///     <tr>
///       <th></th>
///       <th>Infallible Allocation</th>
///       <th>Fallible Allocation</th>
///     </tr>
///   </thead>
///     <tr>
///       <th>By Value</th>
///       <td><a href="#method.alloc"><code>alloc</code></a></td>
///       <td><a href="#method.try_alloc"><code>try_alloc</code></a></td>
///     </tr>
///     <tr>
///       <th>Infallible Initializer Function</th>
///       <td><a href="#method.alloc_with"><code>alloc_with</code></a></td>
///       <td><a href="#method.try_alloc_with"><code>try_alloc_with</code></a></td>
///     </tr>
///   <tbody>
///   </tbody>
/// </table>
///
/// ## Fallible Allocation: The `try_alloc_` Method Prefix
///
/// These allocation methods let you recover from out-of-memory (OOM) scenarios, rather than raising a panic on OOM.
///
/// ```
/// # use oxc_allocator::arena::Arena;
///
/// let arena = Arena::new();
///
/// match arena.try_alloc(MyStruct {
///     // ...
/// }) {
///     Ok(my_struct) => {
///         // Allocation succeeded.
///     }
///     Err(e) => {
///         // Out of memory.
///     }
/// }
///
/// struct MyStruct {
///     // ...
/// }
/// ```
///
/// ## Initializer Functions: The `_with` Method Suffix
///
/// Calling one of the generic `...alloc(x)` methods is essentially equivalent to the matching
/// [`...alloc_with(|| x)`](?search=alloc_with). However if you use `...alloc_with`, then the closure will not be
/// invoked until after allocating space for storing `x` on the heap.
///
/// This can be useful in certain edge-cases related to compiler optimizations. When evaluating for example
/// `arena.alloc(x)`, semantically `x` is first put on the stack and then moved onto the heap. In some cases, the
/// compiler is able to optimize this into constructing `x` directly on the heap, however in many cases it does not.
///
/// The `...alloc_with` functions try to help the compiler be smarter. In most cases doing for example
/// `arena.try_alloc_with(|| x)` on release mode will be enough to help the compiler realize that this
/// optimization is valid and to construct `x` directly onto the heap.
///
/// ### Warning
///
/// These functions critically depend on compiler optimizations to achieve their desired effect.
/// This means that it is not an effective tool when compiling without optimizations on.
///
/// Even when optimizations are on, these functions do not **guarantee** that the value is constructed on the heap.
/// To the best of our knowledge no such guarantee can be made in stable Rust as of 1.54.
///
/// [`Vec<T>`]: std::vec::Vec
/// [`oxc_allocator::Vec`]: crate::Vec
/// [`oxc_allocator::Box::new_in`]: crate::Box::new_in
/// [`alloc`]: Arena::alloc
//
// `#[repr(C)]` plus deliberate field ordering to defeat a store-to-load forwarding hazard on aarch64.
// The fast path reads `cursor_ptr` and `start_ptr`, and writes `cursor_ptr` on every allocation.
// If `cursor_ptr` and `start_ptr` were adjacent (offsets 0 and 8), LLVM's aarch64 backend fuses them
// into a single 16-byte `ldp` instruction. That `ldp` then partial-overlaps the 8-byte `cursor_ptr` store
// from the previous iteration, which breaks store-to-load forwarding and causes a ~3x slowdown in tight allocation loops.
// `current_chunk_footer_ptr` is placed between the two hot pointers so they sit at offsets 0 and 16,
// forcing LLVM to emit two independent 8-byte `ldr`s, each of which forwards cleanly.
// More background here: https://eme64.github.io/blog/2024/06/24/Auto-Vectorization-and-Store-to-Load-Forwarding.html
//
// `cursor_ptr` is first field, as it's the hottest. It can be accessed with no offset.
#[repr(C)]
pub struct Arena<const MIN_ALIGN: usize = 1> {
    /// Bump allocation cursor.
    ///
    /// `Arena` bumps downwards, so this is pointer to the start of the last allocated object in the current chunk,
    /// or to the current chunk's `ChunkFooter` if nothing has been allocated in the current chunk yet.
    ///
    /// When an object is allocated in the arena, the cursor is bumped downwards (towards `start_ptr`),
    /// and the object is written at the new cursor position.
    ///
    /// * When arena is empty, and owns no chunks (`current_chunk_footer_ptr` is `None`):
    ///   This is set to [`EMPTY_ARENA_DATA_PTR`] (same as `start_ptr`).
    /// * When arena owns at least one chunk (`current_chunk_footer_ptr` is `Some`):
    ///   `cursor_ptr` is always in the range `self.start_ptr..=self.current_chunk_footer_ptr`.
    ///
    /// When the current chunk is retired, this pointer is copied into its [`ChunkFooter`]'s
    /// `cursor_ptr` field.
    cursor_ptr: Cell<NonNull<u8>>,

    /// Pointer to footer of current chunk we are bump allocating within.
    ///
    /// `None` if `Arena` is empty (owns no chunks).
    current_chunk_footer_ptr: Cell<Option<NonNull<ChunkFooter>>>,

    /// Pointer to the start of the current chunk's allocatable region.
    ///
    /// When arena owns no chunks (`current_chunk_footer_ptr` is `None`), this is set to [`EMPTY_ARENA_DATA_PTR`]
    /// (equal to `cursor_ptr`).
    ///
    /// [`ChunkFooter::cursor_ptr`] must always be equal to this for the current chunk.
    /// Any code which changes this field must update that too.
    start_ptr: Cell<NonNull<u8>>,

    /// Parent allocator, which backing memory for chunks is allocated from and deallocated to.
    ///
    /// `None` means the global allocator.
    ///
    /// This field is set when the `Arena` is created, and never changes after that.
    /// `Drop` and `reset` rely on this to deallocate each chunk with the same allocator that allocated it.
    ///
    /// Chunks created by [`Arena::from_raw_parts`] are not allocated from this allocator.
    /// Their `ChunkFooter` has `is_fixed_size` set to `true`, and they are deallocated in a different way.
    ///
    /// `+ Sync` is required because `Arena` is `Send`. An `Arena` can be created on one thread
    /// and dropped on another, so the parent allocator can be used from more than one thread.
    ///
    /// [`Arena::from_raw_parts`]: Arena::from_raw_parts
    parent: Option<&'static (dyn GlobalAlloc + Sync)>,

    /// Chunks which the last [`reset`] kept, oldest first, linked by `previous_chunk_footer_ptr`.
    /// When the current chunk is full, the next spare chunk is taken if the allocation fits in it,
    /// before asking the parent allocator. So a re-used `Arena` which does similar work each round
    /// makes no system calls.
    ///
    /// [`reset`]: Arena::reset
    spare_chunk_footer_ptr: Cell<Option<NonNull<ChunkFooter>>>,

    /// Used to track number of allocations made in this `Arena` when `track_allocations` feature is enabled.
    #[cfg(all(feature = "track_allocations", not(feature = "disable_track_allocations")))]
    pub(crate) stats: AllocationStats,
}

impl<const MIN_ALIGN: usize> Arena<MIN_ALIGN> {
    /// Alignment at which all allocations in this arena will be made.
    ///
    /// e.g. if `MIN_ALIGN` is 8, then a `u8` allocated in the arena will be placed at an address
    /// which is a multiple of 8, even though `u8` has no alignment requirements.
    //
    // This constant must be referenced in all code paths which create an `Arena`, in order to validate `MIN_ALIGN`.
    pub const MIN_ALIGN: usize = {
        assert!(MIN_ALIGN.is_power_of_two(), "MIN_ALIGN must be a power of 2");
        assert!(MIN_ALIGN <= CHUNK_ALIGN, "MIN_ALIGN may not be larger than `CHUNK_ALIGN`");
        MIN_ALIGN
    };

    /// Get this arena's minimum alignment.
    ///
    /// All allocations in this arena will be made at an address which is a multiple of this value.
    ///
    /// e.g. if `min_align()` is 8, then a `u8` allocated in the arena will be placed at an address
    /// which is a multiple of 8, even though `u8` has no alignment requirements.
    ///
    /// This value is also available as [`MIN_ALIGN`] constant on the [`Arena`] type itself.
    ///
    /// # Example
    ///
    /// ```
    /// # use oxc_allocator::arena::Arena;
    ///
    /// let arena2 = Arena::<2>::with_min_align();
    /// assert_eq!(arena2.min_align(), 2);
    ///
    /// let arena4 = Arena::<4>::with_min_align();
    /// assert_eq!(arena4.min_align(), 4);
    /// ```
    ///
    /// [`MIN_ALIGN`]: Self::MIN_ALIGN
    #[expect(clippy::unused_self)]
    #[inline(always)]
    pub const fn min_align(&self) -> usize {
        Self::MIN_ALIGN
    }
}

// SAFETY:
// `Arena`s are safe to send between threads because nothing aliases its owned chunks until you start allocating
// from it. But by the time you allocate from it, the returned references to allocations borrow the `Arena` and
// therefore prevent sending the `Arena` across threads until the borrows end.
//
// `parent` is `&'static (dyn GlobalAlloc + Sync)`, which is `Send` and `Sync`. So the parent allocator
// can be used to deallocate chunks on whichever thread the `Arena` is dropped or reset on.
unsafe impl<const MIN_ALIGN: usize> Send for Arena<MIN_ALIGN> {}

impl<const MIN_ALIGN: usize> Debug for Arena<MIN_ALIGN> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `dyn GlobalAlloc` does not implement `Debug`, so only show whether a parent allocator is set
        let mut s = f.debug_struct("Arena");
        s.field("cursor_ptr", &self.cursor_ptr)
            .field("current_chunk_footer_ptr", &self.current_chunk_footer_ptr)
            .field("start_ptr", &self.start_ptr)
            .field("has_parent", &self.parent.is_some())
            .field("spare_chunk_footer_ptr", &self.spare_chunk_footer_ptr);
        #[cfg(all(feature = "track_allocations", not(feature = "disable_track_allocations")))]
        s.field("stats", &self.stats);
        s.finish()
    }
}

/// Footer containing details about a chunk of memory owned by an `Arena`.
///
/// This footer is written into the allocation at its very end.
/// The chunk's bump cursor initially points to the `ChunkFooter`.
/// i.e. The memory region which can be allocated into is `start_ptr..cursor_ptr`.
///
/// Chunks form a linked list with `Arena::current_chunk_footer_ptr` pointing to current chunk's footer,
/// and each chunk's `ChunkFooter::previous_chunk_footer_ptr` pointing to the previous chunk's footer.
/// The list ends with `previous_chunk_footer_ptr` of the oldest chunk being `None`.
///
/// Spare chunks which `Arena::reset` kept form a 2nd list, starting at `Arena::spare_chunk_footer_ptr`.
/// It runs oldest first, so in this list `previous_chunk_footer_ptr` points to the next spare chunk.
///
/// An empty `Arena`, which does not own any memory, has `Arena::current_chunk_footer_ptr` set to `None`.
#[repr(C, align(16))]
#[derive(Debug)]
#[cfg_attr(not(feature = "testing"), expect(clippy::redundant_pub_crate))]
pub(crate) struct ChunkFooter {
    /// Pointer to the start of the allocation backing this chunk.
    ///
    /// This pointer is passed to the `Arena`'s parent allocator (the global allocator by default),
    /// or to system allocator if `is_fixed_size` is `true`, when deallocating the chunk.
    backing_alloc_ptr: NonNull<u8>,

    /// The layout of this chunk's backing allocation.
    layout: Layout,

    /// Link to the previous chunk, or to the next spare chunk for a spare chunk.
    ///
    /// `None` for the last chunk in the linked list.
    previous_chunk_footer_ptr: Cell<Option<NonNull<ChunkFooter>>>,

    /// Meaning of this field depends on whether the chunk is the `Arena`'s current chunk.
    ///
    /// - Current chunk:
    ///   Start of the chunk's allocatable region (same as `Arena::start_ptr`).
    ///   Written when the chunk becomes the current chunk.
    ///   Fixed-size chunks on Linux and Windows grow by committing more memory, and `Arena::grow_fixed_size_chunk`
    ///   updates this field when it does.
    ///   Recording it here makes it available to code which has access to the chunk, but not the `Arena`.
    ///   The current chunk's bump cursor is NOT stored here. `Arena::cursor_ptr` is the authoritative cursor.
    ///
    /// - Retired chunks:
    ///   Bump allocation cursor at the time the chunk was retired.
    ///   Written when the chunk is retired (when the `Arena` moves on to another chunk).
    ///   Only read by `ChunkIter` and `ChunkRawIter` iterators, and `used_bytes` method.
    ///
    /// - Spare chunks: Not used.
    ///
    /// Fixed-size chunks are never retired, so for them this field always holds start of allocatable region.
    cursor_ptr: Cell<NonNull<u8>>,

    /// `true` if backing allocation was made via system allocator (rather than the `Arena`'s parent allocator).
    ///
    /// `Arena`'s [`Drop`] impl uses this to know whether to free the backing allocation via system allocator,
    /// or the `Arena`'s parent allocator.
    ///
    /// Set to `true` for chunks created via [`Arena::from_raw_parts`], `false` otherwise.
    is_fixed_size: bool,

    /// `true` if this fixed-size chunk currently has 2 owners.
    ///
    /// Only used for fixed-size chunks. Always `false` for other chunks.
    ///
    /// - `false` initially. The chunk has 1 owner.
    /// - Set to `true` when a 2nd ownership is acquired (`Allocator::acquire_fixed_size`).
    /// - Set back to `false` when one of the 2 owners releases its ownership (`release_fixed_size_chunk`).
    ///   The chunk is deallocated when its last owner releases its ownership.
    ///
    /// See "Ownership" section of `oxc_allocator::fixed_size` module docs.
    is_double_owned: AtomicBool,

    /// ID of the fixed-size allocator which owns this chunk.
    ///
    /// Set to the `id` passed to `Arena::new_fixed_size` when the chunk is created, and never changed after that.
    /// `0` for all other chunks.
    id: u32,
}

/// We only support alignments of up to 16 bytes for `iter_allocated_chunks`.
const SUPPORTED_ITER_ALIGNMENT: usize = 16;
pub const CHUNK_ALIGN: usize = SUPPORTED_ITER_ALIGNMENT;
pub const CHUNK_FOOTER_SIZE: usize = size_of::<ChunkFooter>();

const _: () = assert!(align_of::<ChunkFooter>() == CHUNK_ALIGN);

/// Sentinel value used for `Arena::start_ptr` and `Arena::cursor_ptr` when the arena owns no chunks.
///
/// This is a dangling, non-null pointer aligned to `CHUNK_ALIGN`, which is `>= MIN_ALIGN` for any valid
/// `MIN_ALIGN`. So the cursor satisfies the `Arena` invariant of being aligned to `MIN_ALIGN`.
///
/// Setting `cursor_ptr == start_ptr == EMPTY_ARENA_DATA_PTR` gives a chunk with zero capacity, so any
/// non-zero-sized allocation fails the fast path bounds check and falls through to the slow path
/// (which allocates a new chunk).
const EMPTY_ARENA_DATA_PTR: NonNull<u8> = NonNull::<ChunkFooter>::dangling().cast::<u8>();
