//! Fixed-size allocator for Linux and Windows, using virtual memory.
//!
//! Address space is reserved up front, and memory is committed lazily, as the Arena grows.
//! See module-level docs in `mod.rs` for why.
//!
//! Reserving and committing memory are OS-specific operations. `VirtualMemory` performs them.
//! It's implemented in `vm_linux.rs` and `vm_windows.rs` (and `vm_miri.rs` under Miri).
//!
//! # Regions
//!
//! In descending order of size:
//!
//! 1. Reserved (`RESERVED_SIZE` = 6 GiB)
//!    The address range we obtain from `VirtualMemory::reserve`.
//!    Address space only, no memory committed.
//!    On Linux, the parts outside the Container are freed as soon as the Container is located
//!    (see `VirtualMemory::trim`), so only the Container remains reserved.
//!
//! 2. Container (`CONTAINER_SIZE` = 2 GiB, `CONTAINER_ALIGN`-aligned = 4 GiB-aligned)
//!    The 4 GiB-aligned region within Reserved where the Arena lives.
//!    Container holds the Committed region, which holds the Chunk.
//!
//! 3. Block (`BLOCK_SIZE` = `CONTAINER_SIZE - 16`)
//!    The cross-platform notion of the Arena's region (sized by the `BLOCK_SIZE` constant).
//!    We avoid using this term here - this implementation works with the page-aligned Container instead,
//!    which is 16 bytes larger than Block. Those 16 trailing bytes are committed but never touched by
//!    the allocator (the cursor never goes above `ChunkFooter`).
//!
//! 4. Committed (page-aligned, dynamic)
//!    Pages within Container which are committed (via `VirtualMemory::commit`).
//!    `start_ptr..container_end_ptr`.
//!    The start expands downwards as the Arena grows.
//!    End is fixed at end of Container's region.
//!
//! 5. Chunk (`start_ptr..footer_ptr + CHUNK_FOOTER_SIZE`)
//!    What the Arena considers its chunk.
//!    Same start point as Committed (expands downwards as the Arena grows).
//!    Except once whole of Container is committed, Chunk starts `MIN_CHUNK_START_OFFSET` bytes after start
//!    of Container, so the Arena never allocates at the very start of the Container (see `mod.rs`).
//!    End point is fixed at Block's end (16 bytes earlier than Container's end).
//!    Only relevant for `INITIAL_CHUNK_SIZE` (what we report to `Arena::from_raw_parts`).
//!
//! # Diagram
//!
//! ```txt
//!                                                           RESERVED (size 6 GiB, page-aligned)
//! <-------------------------------------------------------> Reserved address space (`RESERVED_SIZE` bytes)
//!
//!                                                           CONTAINER (size 2 GiB, align 4 GiB)
//!        <----------------------------->                    Container (`CONTAINER_SIZE` bytes)
//!
//!                                                           BLOCK (size 2 GiB - 16 bytes, align 4 GiB)
//!        <--------------------------->                      Block (`BLOCK_SIZE` bytes = `CONTAINER_SIZE - 16`)
//!                                     ^^                    16 trailing bytes (in Container, past Block)
//!
//!                                                           COMMITTED (page-aligned, dynamic)
//!                                 <---->                    Initially: `INITIAL_COMMIT_SIZE` bytes
//!                    <----------------->                    After growth: Doubles, capped at `CONTAINER_SIZE`
//!                    ^                 ^
//!                    start_ptr         container_end_ptr (fixed)
//!
//!                                                           CHUNK (same start as Committed, same end as Block)
//!                                 <-->                      Initial: `INITIAL_CHUNK_SIZE` = `INITIAL_COMMIT_SIZE - 16`
//!                    <--------------->                      After growth: `committed_size - 16`
//!                                     ^^                    16 trailing bytes (in Committed, past Chunk)
//! ```
//!
//! # Allocation strategy
//!
//! We reserve `CONTAINER_SIZE + CONTAINER_ALIGN` bytes of address space, then locate
//! a `CONTAINER_ALIGN`-aligned Container inside it. Over-reservation gives us room to find an aligned position.
//!
//! The OS only guarantees the reservation is aligned on the page size (Linux), or the allocation granularity
//! (Windows, typically 64 KiB), so we have to align manually. The over-reservation only consumes address space,
//! not physical memory, so the cost is negligible on 64-bit systems (~128 TB of user-mode address space).
//! On Linux, the excess is freed once the Container has been located.
//!
//! Initially we commit only the last `INITIAL_COMMIT_SIZE` bytes of the Container
//! (`FIRST_ALLOCATION_GOAL` = 16 KiB, rounded up to a multiple of `PAGE_SIZE`).
//! This region will contain the `ChunkFooter` at its end, and space for the first batch of allocations.
//! 16 KiB covers the majority of real-world JS/TS files, so in many cases arenas never need to grow.
//! Additional pages are committed lazily by `grow_fixed_size_chunk` as the bump allocator needs them,
//! using a doubling strategy.
//!
//! # Location of `ChunkFooter`
//!
//! There's no reason we couldn't position `ChunkFooter` at the very end of the Container region,
//! but other code relies on it being at a static offset 16 bytes earlier (which it has to be on other platforms).
//! So we do the same here. This is the reason for the 16 byte difference between `BLOCK_SIZE` and `CONTAINER_SIZE`.

use std::{
    alloc::Layout,
    cmp::{max, min},
    ptr::NonNull,
};

use crate::fixed_size::{BLOCK_ALIGN, BLOCK_SIZE};

use super::super::{
    Arena, CHUNK_ALIGN, CHUNK_FOOTER_SIZE, ChunkFooter,
    create::FIRST_ALLOCATION_GOAL,
    utils::{is_pointer_aligned_to, round_down_to, round_mut_ptr_down_to, round_up_to},
};

use super::{MIN_CHUNK_START_OFFSET, PAGE_SIZE, VirtualMemory};

/// Alignment of the Container region.
/// Same as the cross-platform `BLOCK_ALIGN`.
const CONTAINER_ALIGN: usize = BLOCK_ALIGN;

/// Size of Container region = `BLOCK_SIZE` rounded up to a multiple of `PAGE_SIZE` (= 2 GiB).
///
/// The `-16` baked into `BLOCK_SIZE` is there to leave room for a `malloc`-style allocator's per-allocation metadata
/// (see comments in `arena/create.rs`).
/// This doesn't apply to reserving virtual memory - the OS tracks reservations in kernel structures,
/// not in user space. So we work in terms of the page-aligned size, which makes the committed-region tracking cleaner.
/// The committed size is always a multiple of `PAGE_SIZE`.
///
/// The 16 trailing bytes (Container minus Block) are inside our reservation but never used by the `Arena`.
/// Cursor never goes above `ChunkFooter`, which sits at offset `BLOCK_SIZE - CHUNK_FOOTER_SIZE` within the Container.
const CONTAINER_SIZE: usize = round_up_to(BLOCK_SIZE, PAGE_SIZE).unwrap();

/// Total size of address space we reserve.
/// Over-reserve by `CONTAINER_ALIGN` so we can find a `CONTAINER_ALIGN`-aligned region for Container within it.
/// `CONTAINER_SIZE + CONTAINER_ALIGN` is page-aligned (both terms are).
const RESERVED_SIZE: usize = CONTAINER_SIZE + CONTAINER_ALIGN;

/// Size of the region at the end of the Container which is committed initially.
///
/// `FIRST_ALLOCATION_GOAL` (16 KiB), rounded up to a multiple of `PAGE_SIZE`.
/// So 16 KiB, unless `PAGE_SIZE` is larger (64 KiB on Linux).
const INITIAL_COMMIT_SIZE: usize = round_up_to(FIRST_ALLOCATION_GOAL, PAGE_SIZE).unwrap();

const _: () = {
    assert!(PAGE_SIZE.is_power_of_two());
    assert!(CONTAINER_ALIGN.is_power_of_two());
    assert!(CONTAINER_SIZE <= CONTAINER_ALIGN);
    // Initial commit must fit inside the Block, and be a multiple of `PAGE_SIZE`
    // so we can pass it directly to `VirtualMemory::commit`
    assert!(INITIAL_COMMIT_SIZE <= BLOCK_SIZE);
    assert!(INITIAL_COMMIT_SIZE.is_multiple_of(PAGE_SIZE));
    // Container alignment must be a multiple of page size, so the Container is itself page-aligned
    assert!(CONTAINER_ALIGN.is_multiple_of(PAGE_SIZE));
    // `RESERVED_SIZE` must be a multiple of `PAGE_SIZE`. The OS would round it up anyway.
    // We make it explicit so we don't depend on that behaviour.
    assert!(RESERVED_SIZE.is_multiple_of(PAGE_SIZE));
};

/// Offset within the Container of the start of the initially committed region (which contains the `ChunkFooter`).
const INITIAL_COMMITTED_START_OFFSET: usize = CONTAINER_SIZE - INITIAL_COMMIT_SIZE;

/// Initial Chunk size = bytes from start of initially committed region to Block's end.
/// This is the `size` we pass to `Arena::from_raw_parts` in [`Arena::new_fixed_size`].
const INITIAL_CHUNK_SIZE: usize = BLOCK_SIZE - INITIAL_COMMITTED_START_OFFSET;

const _: () = {
    // `from_raw_parts` requires `size >= CHUNK_FOOTER_SIZE` and `size` to be a multiple of `CHUNK_ALIGN` (16)
    assert!(INITIAL_CHUNK_SIZE >= CHUNK_FOOTER_SIZE);
    assert!(INITIAL_CHUNK_SIZE.is_multiple_of(CHUNK_ALIGN));
    // The initially committed region must be page-aligned. `container_ptr` is `CONTAINER_ALIGN`-aligned
    // (which is a multiple of `PAGE_SIZE`), and `INITIAL_COMMITTED_START_OFFSET` is page-aligned by construction.
    assert!(INITIAL_COMMITTED_START_OFFSET.is_multiple_of(PAGE_SIZE));
    // The `ChunkFooter` must live entirely within the initially committed region.
    // Footer occupies `BLOCK_SIZE - CHUNK_FOOTER_SIZE..BLOCK_SIZE` within the Container.
    // Initial commit covers `CONTAINER_SIZE - INITIAL_COMMIT_SIZE..CONTAINER_SIZE`.
    // So footer start must be `>= initial commit start`.
    assert!(BLOCK_SIZE - CHUNK_FOOTER_SIZE >= INITIAL_COMMITTED_START_OFFSET);
    // Initial Chunk must not extend into the first `MIN_CHUNK_START_OFFSET` bytes of the Container
    assert!(INITIAL_COMMITTED_START_OFFSET >= MIN_CHUNK_START_OFFSET);
};

impl<const MIN_ALIGN: usize> Arena<MIN_ALIGN> {
    /// Construct a static-sized [`Arena`] backed by a virtual memory reservation.
    ///
    /// Reserves `RESERVED_SIZE` bytes of address space.
    /// Within that, locates the Container region (`CONTAINER_SIZE` bytes (2 GiB), aligned on `CONTAINER_ALIGN` (4 GiB)).
    /// Then frees the rest of the reservation, if the platform allows it.
    ///
    /// Commits the last `INITIAL_COMMIT_SIZE` bytes of the Container region (where the `ChunkFooter` lives).
    /// Subsequent allocations can grow the committed region downwards on demand via `grow_fixed_size_chunk`.
    /// The `Arena` cannot grow beyond `CONTAINER_SIZE` bytes (2 GiB) - it cannot add further chunks.
    ///
    /// `id` is stored in the `ChunkFooter`, and can be retrieved with [`Arena::fixed_size_id`].
    ///
    /// Returns `None` if reserving, trimming, or the initial commit fails.
    ///
    /// See module-level docs for the rationale and platform-specific allocation strategy.
    ///
    /// # Panics
    ///
    /// Panics if freeing the reservation fails after a failed trim or commit (should never happen).
    pub fn new_fixed_size(id: u32) -> Option<Self> {
        // Reserve `CONTAINER_SIZE + CONTAINER_ALIGN` bytes of address space, without committing any pages
        let reservation_ptr = VirtualMemory::reserve(RESERVED_SIZE).ok()?;

        // Find `CONTAINER_ALIGN`-aligned `container_ptr` within the reservation, by rounding up.
        // If `reservation_ptr` is already 4 GiB-aligned, `container_ptr == reservation_ptr`.
        //
        // For `CONTAINER_ALIGN = 4 GiB`, this `wrapping_neg` form compiles to one fewer instruction
        // than `round_nonnull_ptr_up_to_unchecked`. The AND mask `CONTAINER_ALIGN - 1 = 0xFFFFFFFF`
        // exactly matches the 32-bit register width, so the AND folds into a 32-bit `mov`. For other
        // alignments the helper would be at least as good - this is a 4 GiB-specific micro-optimization.
        //
        // It's also safer. `round_nonnull_ptr_up_to_unchecked` internally computes `addr + (divisor - 1)`,
        // which would be UB if it overflowed. The helper would be sound here today because `reservation_ptr`
        // is the start of a `RESERVED_SIZE` = 6 GiB allocation, so it's at least 6 GiB below `usize::MAX + 1`.
        // Therefore `+ (4 GiB - 1)` cannot overflow. But a future change to constants could silently turn that
        // into a hazard. `wrapping_neg` cannot overflow regardless of inputs.
        //
        // SAFETY: `offset < CONTAINER_ALIGN` and we reserved `CONTAINER_SIZE + CONTAINER_ALIGN` bytes,
        // so `reservation_ptr + offset` is in bounds.
        let container_ptr = unsafe {
            let reservation_addr = reservation_ptr.addr().get();
            let offset = reservation_addr.wrapping_neg() % CONTAINER_ALIGN;
            reservation_ptr.add(offset)
        };
        debug_assert!(is_pointer_aligned_to(container_ptr, CONTAINER_ALIGN));

        // Free the parts of the reservation outside the Container, if the platform allows it.
        // `backing_ptr` and `backing_size` describe what remains of the reservation.
        // If trimming fails, `trim` frees the whole reservation, so just return `None`.
        // SAFETY: `reservation_ptr` was just returned by `VirtualMemory::reserve(RESERVED_SIZE)`.
        // `container_ptr` is derived from `reservation_ptr` (via `add`, above).
        // The Container lies within the reservation (see above).
        // `container_ptr` is aligned on `CONTAINER_ALIGN`, which is a multiple of `PAGE_SIZE` (asserted above).
        // `CONTAINER_SIZE` is a multiple of `PAGE_SIZE` by construction.
        // Nothing outside the Container is accessed after this.
        let (backing_ptr, backing_size) = unsafe {
            VirtualMemory::trim(reservation_ptr, RESERVED_SIZE, container_ptr, CONTAINER_SIZE)
        }
        .ok()?;

        // Get pointer to the start of the initial committed region within the Container
        // (the region that contains `ChunkFooter`).
        // SAFETY: `INITIAL_COMMITTED_START_OFFSET < CONTAINER_SIZE`, and the Container's `CONTAINER_SIZE` bytes
        // are within the reservation, so `container_ptr + INITIAL_COMMITTED_START_OFFSET` is in bounds.
        let committed_ptr = unsafe { container_ptr.add(INITIAL_COMMITTED_START_OFFSET) };
        debug_assert!(is_pointer_aligned_to(committed_ptr, PAGE_SIZE));

        // Commit the initial region - the last `INITIAL_COMMIT_SIZE` bytes of the Container.
        // SAFETY: `committed_ptr` is page-aligned and within the Container, which remains reserved after trimming.
        let commit_result = unsafe { VirtualMemory::commit(committed_ptr, INITIAL_COMMIT_SIZE) };
        if commit_result.is_err() {
            // Commit failed - free the reservation before returning.
            // SAFETY: `backing_ptr` and `backing_size` were just returned by `VirtualMemory::trim`.
            unsafe { VirtualMemory::free(backing_ptr, backing_size) }.unwrap_or_else(|err| {
                panic!("Freeing virtual memory reservation failed during cleanup: {err}");
            });
            return None;
        }

        // Layout of what remains of the reservation, to store in `ChunkFooter` for record-keeping.
        // `dealloc_fixed_size_arena_chunk` passes its size to `VirtualMemory::free`.
        // SAFETY: `PAGE_SIZE` is a power of 2 (asserted above).
        // `VirtualMemory::trim` returns a size no larger than the reservation's size (`RESERVED_SIZE`),
        // which is a multiple of `PAGE_SIZE`, and much less than `isize::MAX`. So rounding `backing_size`
        // up to a multiple of `PAGE_SIZE` cannot exceed `isize::MAX`.
        let backing_layout = unsafe { Layout::from_size_align_unchecked(backing_size, PAGE_SIZE) };

        // Construct the Arena via `from_raw_parts`.
        //
        // It writes the `ChunkFooter` at `start_ptr + INITIAL_CHUNK_SIZE - CHUNK_FOOTER_SIZE`
        // = `container_addr + BLOCK_SIZE - CHUNK_FOOTER_SIZE`, so `ChunkFooter` ends 16 bytes before end of Container.
        // This is the position other code expects it to be.
        //
        // SAFETY:
        // * `committed_ptr` is page-aligned (so `CHUNK_ALIGN`-aligned, since `PAGE_SIZE >= CHUNK_ALIGN`).
        // * `INITIAL_CHUNK_SIZE` is asserted statically to be `>= CHUNK_FOOTER_SIZE` and a multiple of `CHUNK_ALIGN`.
        // * `committed_ptr..committed_ptr + INITIAL_CHUNK_SIZE` lies within
        //   `backing_ptr..backing_ptr + backing_size`: The Container is within what remains of the reservation
        //   after trimming, and `committed_ptr + INITIAL_CHUNK_SIZE` = Block end <= Container end.
        // * `backing_ptr` and `backing_size` describe what remains of a reservation made by `VirtualMemory::reserve`.
        //   The Arena's `Drop` impl delegates to `dealloc_fixed_size_arena_chunk` (because `is_fixed_size` is `true`),
        //   which frees it by passing `backing_ptr` and `backing_layout.size()` to `VirtualMemory::free`.
        // * The initially committed region contains both `committed_ptr` and the `ChunkFooter` slot,
        //   so writes there are valid.
        // * The chunk region is the committed part of a block reserved by this function,
        //   so the chunk can grow by committing more memory in the Container.
        let arena = unsafe {
            Self::from_raw_parts(committed_ptr, INITIAL_CHUNK_SIZE, backing_ptr, backing_layout, id)
        };

        Some(arena)
    }

    /// Attempt to grow the [`Arena`]'s current chunk in place to accommodate an allocation of `layout`.
    ///
    /// Commits more pages within the existing reservation, using a doubling strategy.
    /// Growth is bounded so the committed region grows at most to cover all of the Container region.
    ///
    /// If the chunk can be grown in place to accommodate the request:
    /// * Returns `Some(new_ptr)`, where `new_ptr` is the pointer to write the layout at.
    /// * Updates `start_ptr`, and records the new value in `ChunkFooter::cursor_ptr`.
    /// * Does NOT update `Arena::cursor_ptr` - that is left to the caller.
    ///
    /// Returns `None` if growth is not possible, due to any of:
    /// * All of Container region is already committed, so no further growth is possible.
    /// * There is insufficient space for `layout`, even with whole Container region committed.
    /// * `VirtualMemory::commit` failed.
    ///
    /// # SAFETY
    ///
    /// * `Arena` must be fixed-size (created via `Arena::new_fixed_size`, or via `Arena::from_fixed_size_block`).
    /// * Arena must not be able to accommodate an allocation of `layout` within current chunk, prior to growing it.
    pub(in super::super) unsafe fn grow_fixed_size_chunk(
        &self,
        layout: Layout,
    ) -> Option<NonNull<u8>> {
        #[cfg(debug_assertions)]
        {
            let footer_ptr = self.current_chunk_footer_ptr.get().expect("Arena has no chunks");
            // SAFETY: `footer_ptr` always points to a valid `ChunkFooter`
            let footer = unsafe { footer_ptr.as_ref() };
            assert!(
                footer.is_fixed_size,
                "Only fixed-size allocators should be passed to `Arena::grow_fixed_size_chunk`"
            );
        }

        let chunk_start_ptr = self.start_ptr.get();
        let cursor_ptr = self.cursor_ptr.get().as_ptr();
        let chunk_start_addr = chunk_start_ptr.addr().get();

        // Compute the Container's start, and the page-aligned upper bound of the Committed region.
        // `current_committed_size`, `new_committed_size`, and `new_committed_start_addr` are all
        // multiples of `PAGE_SIZE` by construction (since `container_addr` and `CONTAINER_SIZE` are
        // both page-aligned) - no separate page-alignment rounding step needed.
        let container_start_addr = round_down_to(chunk_start_addr, CONTAINER_ALIGN);
        let container_end_addr = container_start_addr + CONTAINER_SIZE;
        // Lowest address that Chunk can start at (see `MIN_CHUNK_START_OFFSET` in `mod.rs`)
        let min_chunk_start_addr = container_start_addr + MIN_CHUNK_START_OFFSET;

        // Compute the new pointer the same way as allocation fast path (`Arena::try_alloc_layout_fast`).
        // See comments in that method for rationale and codegen notes.
        let new_ptr = cursor_ptr.wrapping_sub(layout.size());
        let align = max(layout.align(), MIN_ALIGN);
        let new_ptr = round_mut_ptr_down_to(new_ptr, align);

        // Bail if `new_ptr` is out of bounds of the Container, or in the first `MIN_CHUNK_START_OFFSET` bytes of it.
        // The wrapping-sub trick (same as in `try_alloc_layout_fast`) detects this with a single branch.
        //
        // This handles two cases:
        // 1. The request is too large to fit, even with the whole Container fully committed.
        // 2. The Container is already fully committed (`chunk_start_addr == min_chunk_start_addr`).
        if new_ptr.addr().wrapping_sub(min_chunk_start_addr) > isize::MAX as usize {
            return None;
        }
        // SAFETY: The bounds check above ensures `new_ptr` is in bounds of the Container, so it cannot be null
        let new_ptr = unsafe { NonNull::new_unchecked(new_ptr) };

        // Chunk starts at same point as Committed region, which is page-aligned, unless the whole Container
        // is already committed. In that case, chunk starts at `min_chunk_start_addr`, and the check above bails out,
        // because caller guarantees `new_ptr < chunk_start_addr`.
        // So here `chunk_start_addr` is the start of Committed region, and is page-aligned.
        debug_assert!(is_pointer_aligned_to(chunk_start_ptr, PAGE_SIZE));

        // Compute the new Committed region start as whichever of the following results in a larger Committed region:
        // 1. Doubling: Extend committed region to twice its current size, capped at full Container size.
        // 2. Needed: Extend it down far enough to cover `new_ptr` (page-aligned).
        // The lower of the two starts wins, since lower start = more committed memory.
        //
        // `chunk_start_addr - current_committed_size` cannot underflow, since Container is 4 GiB aligned,
        // and `chunk_start_ptr` is within the Container. Therefore `chunk_start_addr >= 4 GiB`.
        // `current_committed_size` is at most `CONTAINER_SIZE` (2 GiB).
        let current_committed_size = container_end_addr - chunk_start_addr;
        let doubling_start_addr =
            max(chunk_start_addr - current_committed_size, container_start_addr);

        let needed_start_addr = round_down_to(new_ptr.addr().get(), PAGE_SIZE);

        let new_committed_start_addr = min(doubling_start_addr, needed_start_addr);
        debug_assert!(new_committed_start_addr.is_multiple_of(PAGE_SIZE));
        debug_assert!(new_committed_start_addr >= container_start_addr);

        // Caller guarantees `new_ptr < chunk_start_addr` (chunk could not service the allocation without growing).
        // So `new_committed_start_addr` must be before `chunk_start_addr`, and this subtraction cannot underflow,
        // or result in 0.
        let delta_committed = chunk_start_addr - new_committed_start_addr;
        debug_assert!(delta_committed > 0);

        // SAFETY: `new_committed_start_addr >= container_start_addr`, so subtracting `delta_committed`
        // from `chunk_start_ptr` stays in-bounds of the Container, which remains reserved after trimming
        let new_committed_start_ptr = unsafe { chunk_start_ptr.sub(delta_committed) };
        debug_assert!(is_pointer_aligned_to(new_committed_start_ptr, PAGE_SIZE));

        // Commit the new pages: `new_committed_start_ptr..chunk_start_ptr`.
        // SAFETY: `new_committed_start_ptr` is page-aligned, and `new_committed_start_ptr..chunk_start_ptr`
        // is within the Container, which remains reserved after trimming. `delta_committed` is non-zero.
        let commit_result =
            unsafe { VirtualMemory::commit(new_committed_start_ptr, delta_committed) };
        if commit_result.is_err() {
            return None;
        }

        // Chunk starts at same point as Committed region, unless the whole Container is now committed.
        // In that case, chunk starts at `min_chunk_start_addr`, so the `Arena` never allocates at the very start
        // of the Container.
        // Either way, `new_ptr` is within the chunk. The check above ensures `new_ptr >= min_chunk_start_addr`,
        // and `new_committed_start_addr <= needed_start_addr <= new_ptr`.
        let new_chunk_start_ptr = if new_committed_start_addr == container_start_addr {
            // SAFETY: `MIN_CHUNK_START_OFFSET < BLOCK_SIZE <= CONTAINER_SIZE` (checked in `mod.rs`),
            // so this is within the Container
            unsafe { new_committed_start_ptr.add(MIN_CHUNK_START_OFFSET) }
        } else {
            new_committed_start_ptr
        };

        self.start_ptr.set(new_chunk_start_ptr);

        // Record new start of chunk in `ChunkFooter` too.
        // SAFETY: Caller guarantees `Arena` is fixed-size, so it has a current chunk.
        // `current_chunk_footer_ptr` always points to a valid `ChunkFooter`.
        let footer = unsafe { self.current_chunk_footer_ptr.get().unwrap_unchecked().as_ref() };
        footer.cursor_ptr.set(new_chunk_start_ptr);

        Some(new_ptr)
    }
}

/// Deallocate the chunk whose footer is pointed to by `footer_ptr`, when the chunk is fixed size,
/// created via `Arena::new_fixed_size`.
///
/// `release_fixed_size_chunk` calls this function when the last owner of the chunk releases it.
///
/// This frees what remains of the reservation (committed and uncommitted parts) via `VirtualMemory::free`.
///
/// # SAFETY
///
/// * `footer_ptr` must point to a valid `ChunkFooter`.
/// * `ChunkFooter` must be for a fixed size chunk.
/// * Chunk must have been created via `Arena::new_fixed_size`.
pub unsafe fn dealloc_fixed_size_arena_chunk(footer_ptr: NonNull<ChunkFooter>) {
    // Create `&ChunkFooter` reference in a block, to ensure it is not live when we deallocate the chunk's memory
    // (which contains the `ChunkFooter`)
    let (backing_alloc_ptr, layout, is_fixed_size) = {
        // SAFETY: Caller guarantees that `footer_ptr` points to a valid `ChunkFooter`
        let footer = unsafe { footer_ptr.as_ref() };
        (footer.backing_alloc_ptr, footer.layout, footer.is_fixed_size)
    };

    debug_assert!(
        is_fixed_size,
        "Only fixed-size allocators should be passed to `dealloc_fixed_size_arena_chunk` to deallocate"
    );

    // SAFETY: Each `ChunkFooter`'s `backing_alloc_ptr` and `layout` describe its backing allocation.
    // Caller guarantees chunk was created with `Arena::new_fixed_size`, so `backing_alloc_ptr` and `layout.size()`
    // are the pointer and size returned by `VirtualMemory::trim` for a reservation made by `VirtualMemory::reserve`.
    unsafe { VirtualMemory::free(backing_alloc_ptr, layout.size()) }.unwrap_or_else(|err| {
        panic!("Freeing virtual memory reservation failed: {err}");
    });
}

#[cfg(test)]
mod tests {
    use std::alloc::Layout;

    use super::*;

    /// Address of start of the chunk.
    /// This is start of the committed region, unless the whole Container is committed
    /// (see `grow_fixed_size_chunk`).
    ///
    /// Also checks that `ChunkFooter` records the same start pointer as the `Arena`.
    fn chunk_start_addr(arena: &Arena) -> usize {
        let start_ptr = arena.start_ptr.get();
        let footer_ptr = arena.current_chunk_footer_ptr.get().unwrap();
        // SAFETY: `footer_ptr` always points to a valid `ChunkFooter`
        let footer = unsafe { footer_ptr.as_ref() };
        assert_eq!(footer.cursor_ptr.get(), start_ptr);
        start_ptr.addr().get()
    }

    /// Size of the chunk's data region (chunk size minus the `ChunkFooter`).
    fn data_capacity(arena: &Arena) -> usize {
        let start_addr = chunk_start_addr(arena);
        let data_end_addr = arena.data_end_ptr().addr().get();
        data_end_addr - start_addr
    }

    /// Bytes still available for allocation in the current chunk (cursor minus start).
    fn available(arena: &Arena) -> usize {
        let start_addr = chunk_start_addr(arena);
        let cursor_addr = arena.cursor_ptr().addr().get();
        cursor_addr - start_addr
    }

    /// Maximum single allocation that can fit. Block size minus the first `MIN_CHUNK_START_OFFSET` bytes
    /// (never used), minus the `ChunkFooter`.
    /// Block = `CONTAINER_SIZE - 16`. Footer occupies the last `CHUNK_FOOTER_SIZE` bytes of Block.
    const MAX_ALLOCATION: usize = BLOCK_SIZE - MIN_CHUNK_START_OFFSET - CHUNK_FOOTER_SIZE;
    const MALLOC_OVERHEAD: usize = CONTAINER_SIZE - BLOCK_SIZE;
    const OVERHEAD: usize = MALLOC_OVERHEAD + CHUNK_FOOTER_SIZE;

    #[test]
    fn growth_flow() {
        let arena: Arena = Arena::new_fixed_size(0).unwrap();
        let initial_start_addr = chunk_start_addr(&arena);

        // 1. Initial chunk is sized for `INITIAL_COMMIT_SIZE`
        let initial_capacity = INITIAL_COMMIT_SIZE - OVERHEAD;
        assert_eq!(data_capacity(&arena), initial_capacity);
        assert_eq!(available(&arena), initial_capacity);

        // Sanity-check that real allocations work in the initial chunk
        let byte_a = arena.alloc(0xAAu8);
        assert_eq!(*byte_a, 0xAA);
        let mut consumed = 1;

        // 2. Bulk allocation that fits within initial capacity - chunk doesn't grow, `start_ptr` unchanged.
        // 8 KiB if `INITIAL_COMMIT_SIZE` is 16 KiB.
        let alloc_size1 = INITIAL_COMMIT_SIZE / 2;
        arena.alloc_layout(Layout::from_size_align(alloc_size1, 1).unwrap());
        consumed += alloc_size1;
        assert_eq!(chunk_start_addr(&arena), initial_start_addr);
        assert_eq!(data_capacity(&arena), initial_capacity);
        assert_eq!(available(&arena), initial_capacity - consumed);

        // 3. Bulk allocation that overflows current chunk - chunk grows in place, committed region doubles.
        // `start_ptr` moves down by `INITIAL_COMMIT_SIZE` (the previous committed size). If a new
        // chunk had been allocated instead of growing in place, `start_ptr` would be at an unrelated address.
        // 12 KiB if `INITIAL_COMMIT_SIZE` is 16 KiB.
        let alloc_size2 = INITIAL_COMMIT_SIZE / 4 * 3;
        arena.alloc_layout(Layout::from_size_align(alloc_size2, 1).unwrap());
        consumed += alloc_size2;
        let capacity_after_grow1 = 2 * INITIAL_COMMIT_SIZE - OVERHEAD;
        assert_eq!(chunk_start_addr(&arena), initial_start_addr - INITIAL_COMMIT_SIZE);
        assert_eq!(data_capacity(&arena), capacity_after_grow1);
        assert_eq!(available(&arena), capacity_after_grow1 - consumed);

        // Verify writes still work after the grow, and the earlier `byte_a` was not corrupted
        let byte_b = arena.alloc(0xBBu8);
        assert_eq!(*byte_b, 0xBB);
        assert_eq!(*byte_a, 0xAA);
        consumed += 1;

        // 4. Another overflow - chunk grows in place again. `start_ptr` moves down by another
        // `2 * INITIAL_COMMIT_SIZE` (committed size before this grow), so `3 * INITIAL_COMMIT_SIZE`
        // total below the initial position.
        // 20 KiB if `INITIAL_COMMIT_SIZE` is 16 KiB.
        let alloc_size3 = INITIAL_COMMIT_SIZE / 4 * 5;
        arena.alloc_layout(Layout::from_size_align(alloc_size3, 1).unwrap());
        consumed += alloc_size3;
        let capacity_after_grow2 = 4 * INITIAL_COMMIT_SIZE - OVERHEAD;
        assert_eq!(chunk_start_addr(&arena), initial_start_addr - 3 * INITIAL_COMMIT_SIZE);
        assert_eq!(data_capacity(&arena), capacity_after_grow2);
        assert_eq!(available(&arena), capacity_after_grow2 - consumed);

        // Both single-byte allocations still intact after the second grow
        assert_eq!(*byte_a, 0xAA);
        assert_eq!(*byte_b, 0xBB);

        // 5. Dropping frees the reservation via `VirtualMemory::free` and doesn't panic
        drop(arena);
    }

    /// Verify the doubling-growth strategy is bounded at `CONTAINER_SIZE`.
    ///
    /// We push the committed region just past `CONTAINER_SIZE / 2`, then trigger another grow.
    /// The unclamped doubling target would exceed `CONTAINER_SIZE`, so the `max(_, container_start_ptr)`
    /// clamp in `grow_fixed_size_chunk` must kick in. The grow should still succeed, with committed
    /// pinned at exactly `CONTAINER_SIZE` (the whole Container).
    /// The chunk then starts `MIN_CHUNK_START_OFFSET` bytes after start of the Container.
    #[test]
    fn grow_capped_at_container_size() {
        let arena: Arena = Arena::new_fixed_size(0).unwrap();
        let initial_start_addr = chunk_start_addr(&arena);
        let container_end_addr = initial_start_addr + INITIAL_COMMIT_SIZE;

        // Step 1: A large allocation that pushes committed region just past `CONTAINER_SIZE / 2`.
        // Allocating `CONTAINER_SIZE / 2` bytes lands `new_ptr` 64 bytes inside a page
        // (the data region ends 64 bytes before the Container end, and `64 % PAGE_SIZE != 0`),
        // so the page-rounding pulls `needed_start` down by an extra page.
        // Result: committed = `CONTAINER_SIZE / 2 + PAGE_SIZE`.
        let alloc_size1 = CONTAINER_SIZE / 2;
        arena.alloc_layout(Layout::from_size_align(alloc_size1, 1).unwrap());
        let committed_after_1 = CONTAINER_SIZE / 2 + PAGE_SIZE;
        assert_eq!(chunk_start_addr(&arena), container_end_addr - committed_after_1);
        assert_eq!(data_capacity(&arena), committed_after_1 - OVERHEAD);
        assert_eq!(available(&arena), committed_after_1 - OVERHEAD - alloc_size1);
        // Confirm we're past the half-way point so doubling would overshoot
        assert!(committed_after_1 * 2 > CONTAINER_SIZE);

        // Step 2: A small allocation that triggers a further grow.
        // Doubling target would be `2 * (CONTAINER_SIZE / 2 + PAGE_SIZE)`, which would exceed `CONTAINER_SIZE`.
        // Check that committed region is clamped to `CONTAINER_SIZE` maximum,
        // and chunk starts `MIN_CHUNK_START_OFFSET` bytes after start of the Container.
        let alloc_size2 = 100 * 1024; // 100 KiB - much less than the remaining ~1 GiB
        arena.alloc_layout(Layout::from_size_align(alloc_size2, 1).unwrap());
        let capacity = CONTAINER_SIZE - MIN_CHUNK_START_OFFSET - OVERHEAD;
        assert_eq!(
            chunk_start_addr(&arena),
            container_end_addr - (CONTAINER_SIZE - MIN_CHUNK_START_OFFSET)
        );
        assert_eq!(data_capacity(&arena), capacity);
        assert_eq!(available(&arena), capacity - alloc_size1 - alloc_size2);
    }

    /// Filling the `Arena` completely puts the last allocation `MIN_CHUNK_START_OFFSET` bytes after start
    /// of the block, not at the very start of the block.
    #[test]
    fn alloc_max_capacity_succeeds() {
        let arena: Arena = Arena::new_fixed_size(0).unwrap();
        let ptr = arena.alloc_layout(Layout::from_size_align(MAX_ALLOCATION, 1).unwrap());
        // SAFETY: `arena` was created with `Arena::new_fixed_size`
        let block_ptr = unsafe { arena.fixed_size_block_ptr() };
        assert_eq!(ptr.addr().get() - block_ptr.addr().get(), MIN_CHUNK_START_OFFSET);
    }

    /// Once the `Arena` is full, its chunk does not start on a page boundary.
    /// A further allocation calls `grow_fixed_size_chunk` in that state, which must fail cleanly.
    #[test]
    #[should_panic(expected = "out of memory")]
    fn alloc_after_max_capacity_panics() {
        let arena: Arena = Arena::new_fixed_size(0).unwrap();
        arena.alloc_layout(Layout::from_size_align(MAX_ALLOCATION, 1).unwrap());
        arena.alloc_layout(Layout::from_size_align(1, 1).unwrap());
    }

    #[test]
    #[should_panic(expected = "out of memory")]
    fn alloc_one_byte_beyond_max_capacity_panics() {
        let arena: Arena = Arena::new_fixed_size(0).unwrap();
        arena.alloc_layout(Layout::from_size_align(MAX_ALLOCATION + 1, 1).unwrap());
    }

    #[test]
    #[should_panic(expected = "out of memory")]
    fn alloc_isize_max_panics() {
        let arena: Arena = Arena::new_fixed_size(0).unwrap();
        arena.alloc_layout(Layout::from_size_align(isize::MAX as usize, 1).unwrap());
    }

    /// Boundary cases for `grow_fixed_size_chunk`'s page rounding.
    ///
    /// Both sub-cases trigger a grow where `needed_start` wins over `doubling_start`
    /// (so the rounding logic is what determines the committed region), and verify that:
    /// * Case A: `new_ptr` lands exactly on a page boundary - `round_down` is a no-op.
    /// * Case B: `new_ptr` lands 1 byte below a page boundary - `round_down` pulls back by
    ///   `PAGE_SIZE - 1` (max possible rounding).
    ///
    /// Both should produce the same committed region size, exercising `round_down` at its boundaries.
    #[test]
    fn grow_page_rounding_boundaries() {
        // Case A: `new_ptr.addr()` is page-aligned, so `round_down` is identity.
        // For this, `alloc_size = pages * PAGE_SIZE - OVERHEAD`
        // (cursor starts `OVERHEAD` bytes below the container's top page boundary).
        // Smallest `pages` with `alloc_size > 2 * INITIAL_COMMIT_SIZE - OVERHEAD` (the doubling threshold)
        // is `2 * INITIAL_COMMIT_SIZE / PAGE_SIZE + 1`.
        // If `INITIAL_COMMIT_SIZE` is 16 KiB and `PAGE_SIZE` is 4 KiB, that's 9 pages.
        let pages = 2 * INITIAL_COMMIT_SIZE / PAGE_SIZE + 1;
        {
            let arena: Arena = Arena::new_fixed_size(0).unwrap();
            let alloc_size = pages * PAGE_SIZE - OVERHEAD;
            arena.alloc_layout(Layout::from_size_align(alloc_size, 1).unwrap());
            // Committed = `pages * PAGE_SIZE`. Allocation exactly fills the chunk
            assert_eq!(data_capacity(&arena), pages * PAGE_SIZE - OVERHEAD);
            assert_eq!(available(&arena), 0);
        }

        // Case B: `new_ptr.addr()` is 1 byte below a page boundary - max rounding pulls committed
        // up by another full page.
        {
            let arena: Arena = Arena::new_fixed_size(0).unwrap();
            // 1 byte more than an alloc_size that would give a `pages - 1` page commit
            let alloc_size = (pages - 1) * PAGE_SIZE - OVERHEAD + 1;
            arena.alloc_layout(Layout::from_size_align(alloc_size, 1).unwrap());
            // Same committed size as Case A: rounding stretched it to `pages` pages
            assert_eq!(data_capacity(&arena), pages * PAGE_SIZE - OVERHEAD);
            // `PAGE_SIZE - 1` bytes left over (the rounding distance)
            assert_eq!(available(&arena), PAGE_SIZE - 1);
        }
    }

    /// Verify that `Arena::reset` keeps the (possibly-grown) committed region intact.
    ///
    /// After reset, the cursor returns to the top of the chunk but the committed region is unchanged,
    /// so subsequent allocations reuse the previously-committed memory without triggering another grow.
    #[test]
    fn reset_preserves_grown_chunk() {
        let mut arena: Arena = Arena::new_fixed_size(0).unwrap();
        let initial_start_addr = chunk_start_addr(&arena);

        // Trigger a grow by allocating just over initial capacity
        arena.alloc_layout(Layout::from_size_align(INITIAL_COMMIT_SIZE, 1).unwrap());
        let capacity_after_grow = 2 * INITIAL_COMMIT_SIZE - OVERHEAD;
        let start_after_grow = initial_start_addr - INITIAL_COMMIT_SIZE;
        assert_eq!(chunk_start_addr(&arena), start_after_grow);
        assert_eq!(data_capacity(&arena), capacity_after_grow);
        assert_eq!(available(&arena), capacity_after_grow - INITIAL_COMMIT_SIZE);

        // Reset: cursor returns to the top, but the grown chunk persists
        arena.reset();
        assert_eq!(chunk_start_addr(&arena), start_after_grow);
        assert_eq!(data_capacity(&arena), capacity_after_grow);
        assert_eq!(available(&arena), capacity_after_grow);

        // Sanity-check writes work after reset
        let v = arena.alloc(0xCDu8);
        assert_eq!(*v, 0xCD);

        // Allocate the rest of the (already-grown) chunk - should not trigger a new grow
        let remaining = available(&arena);
        arena.alloc_layout(Layout::from_size_align(remaining, 1).unwrap());
        assert_eq!(chunk_start_addr(&arena), start_after_grow);
        assert_eq!(data_capacity(&arena), capacity_after_grow);
        assert_eq!(available(&arena), 0);
    }
}
