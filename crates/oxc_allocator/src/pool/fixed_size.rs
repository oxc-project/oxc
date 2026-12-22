use std::sync::Mutex;

#[cfg(target_os = "windows")]
use std::sync::Condvar;

use oxc_data_structures::stack::Stack;

use crate::{
    Allocator,
    arena::CHUNK_FOOTER_SIZE,
    fixed_size::{
        ACTIVE_SIZE, BLOCK_SIZE, BUFFER_SIZE, CURSOR_MIN_ALIGN, RAW_METADATA_ALIGN,
        RAW_METADATA_SIZE,
    },
};

/// A thread-safe pool for reusing [`Allocator`] instances, that uses fixed-size allocators,
/// suitable for use with raw transfer.
///
/// Has different behavior depending on platform.
/// Implementation for Windows is different, due to Windows' lack of virtual memory overcommit.
///
/// # Design
/// This pool is designed for the linter to use with JS plugins.
///
/// There are 3 possible scenarios:
///
/// ## 1. JS plugins not in use
///
/// Linter will use `StandardAllocatorPool`, so not relevant here.
///
/// ## 2. JS plugins in use, but no `import` plugin
///
/// Parse + lint happen one after the other, on a single thread.
/// Files are parsed directly into fixed-size allocators. After linting, the allocator is returned to the pool.
///
/// Therefore, no more than `thread_count` fixed-size allocators exist concurrently.
///
/// ## 3. Both JS plugins and `import` plugin in use
///
/// Multi-file analysis is enabled. Many ASTs may be parsed and held in memory - many more than `thread_count`.
/// Linter parses ASTs into standard allocators.
/// When it is time to lint AST with JS plugins, AST is copied into a fixed-size allocator.
/// After linting, the fixed-size allocator is returned to the pool.
/// The last step happens on maximum `thread_count` threads simultaneously.
///
/// Therefore, no more than `thread_count` fixed-size allocators exist concurrently.
///
/// ## All scenarios
///
/// In all scenarios, `thread_count` fixed-size allocators is sufficient for the workload.
///
/// We handle both scenarios (2) and (3) the same way, but implemented differently on Windows and Linux/Mac.
///
/// * Linux/Mac: No problem creating `thread_count` allocators.
///   That is sufficient for the workload. Pool will not need to grow.
///
/// * Windows: There may not be enough memory for `thread_count` allocators.
///   We create a pool of as close to `thread_count` allocators as possible.
///   If an allocator is unavailable in pool, thread blocks until another thread is finished with one.
///
/// On all platforms, the pool is not growable after it's created, and that is sufficient for the workload.
pub struct FixedSizeAllocatorPool {
    /// Allocators currently in the pool.
    /// We use a `Stack` because it's faster than `Vec` for `push` and `pop`,
    /// and those are the operations we do while `Mutex` lock is held.
    /// The shorter the time lock is held, the less contention there is.
    allocators: Mutex<Stack<FixedSizeAllocator>>,

    /// Condition variable used to signal when an allocator is returned to the pool.
    /// Threads blocked in [`Self::get`] waiting for an allocator will be woken up
    /// when [`Self::add`] returns an allocator to the pool.
    ///
    /// Only used on Windows. On *nix systems, we don't need this synchronization.
    #[cfg(target_os = "windows")]
    available: Condvar,
}

impl FixedSizeAllocatorPool {
    /// Create a new [`FixedSizeAllocatorPool`] containing `thread_count` allocators.
    ///
    /// Linux/Mac implementation.
    ///
    /// On Linux, fixed-size allocators reserve address space up front, and only commit memory as they need it.
    /// Mac overcommits virtual memory. Either way, creating a number of allocators equal to the number of threads
    /// should be easily possible, and they'll primarily consume only virtual memory, not physical memory.
    ///
    /// The pool is not growable. Calling [`get`] on this pool when it's empty will panic.
    ///
    /// # Panics
    /// Panics if cannot create `thread_count` allocators. This should be impossible if `thread_count` is accurate.
    ///
    /// [`get`]: Self::get
    #[cfg(not(target_os = "windows"))]
    pub fn new(thread_count: usize) -> Self {
        let mut allocators = Stack::with_capacity(thread_count);

        // Create `thread_count` allocators
        for i in 0..thread_count {
            // It's impossible to create more than `u32::MAX` allocators, as `u32::MAX` x 4 GiB allocations would
            // consume almost the entirety of a 64-bit address space. No platform has such a large address space.
            // Typically they use 48 bit address space, or 53 bit at most.
            #[expect(clippy::cast_possible_truncation)]
            let allocator = FixedSizeAllocator::try_new(i as u32).unwrap();
            allocators.push(allocator);
        }

        Self { allocators: Mutex::new(allocators) }
    }

    /// Create a new [`FixedSizeAllocatorPool`] containing *up to* `thread_count` allocators.
    ///
    /// Windows implementation.
    ///
    /// Windows doesn't overcommit virtual memory, so it's easy to hit OOM.
    /// We want to use as many allocators as we can up to `thread_count`, but without exhausting memory,
    /// and without leaving the system starved of memory for *other* allocations.
    ///
    /// So we create as many allocators as we can, up to `thread_count + 1`, and then discard the last one.
    /// This should guarantee that there's at least 4 GiB of memory left for other allocations.
    ///
    /// If we didn't return one allocator's memory back to the system, then it'd be pot luck whether you might get OOM,
    /// depending on exactly how much memory the system has available in total.
    ///
    /// Each allocator is 4 GiB in size, so if system has 16.01 GiB of memory available, we could succeed in creating
    /// 4 x 4 GiB allocators, but that'd only leave 10 MiB of memory free. Likely then some other allocation
    /// (e.g. creating a normal `Allocator`, or even allocating a heap `String`) would fail due to OOM later on.
    ///
    /// Note that "memory available" on Windows does not mean "how much RAM the system has".
    /// It includes the swap file, the size of which depends on how much free disk space the system has.
    /// So numbers like 16.01 GiB are not at all out of the question.
    ///
    /// The pool is not growable. Calling [`get`] on this pool when it's empty will block the calling thread
    /// until another thread returns an allocator to the pool.
    ///
    /// # Panics
    /// Panics if cannot create at least 1 allocator.
    ///
    /// [`get`]: Self::get
    #[cfg(target_os = "windows")]
    pub fn new(thread_count: usize) -> Self {
        // Capacity is `thread_count + 1`, because we want to give 1 allocator back to system
        let capacity = thread_count + 1;

        let mut allocators = Stack::with_capacity(capacity);

        // Get as many allocators as possible, up to `capacity`
        for i in 0..capacity {
            // It's impossible to create more than `u32::MAX` allocators, as `u32::MAX` x 4 GiB allocations would
            // consume almost the entirety of a 64-bit address space. No platform has such a large address space.
            // Typically they use 48 bit address space, or 53 bit at most.
            #[expect(clippy::cast_possible_truncation)]
            let allocator = FixedSizeAllocator::try_new(i as u32);
            let Ok(allocator) = allocator else { break };
            allocators.push(allocator);
        }

        // Discard last allocator if we have more than 1.
        // This leaves pool containing between 1 and `thread_count` allocators.
        match allocators.len() {
            // If we can't create even 1 allocator, panic
            0 => panic!("Insufficient memory to create fixed-size allocator pool"),
            // If we only got 1, keep it.
            // If system has just over 4 GiB memory available in total, OOM is possible later.
            // But what else can we do in this case?
            1 => {}
            // Otherwise, discard the last allocator we got, to leave memory free for other allocations
            _ => {
                allocators.pop();
            }
        }

        Self { allocators: Mutex::new(allocators), available: Condvar::new() }
    }

    /// Retrieve an [`Allocator`] from the pool.
    ///
    /// Linux/Mac implementation.
    ///
    /// # Panics
    ///
    /// * Panics if the pool is empty.
    /// * Panics if the underlying mutex is poisoned.
    #[cfg(not(target_os = "windows"))]
    pub fn get(&self) -> Allocator {
        // Try to get an allocator from the pool.
        // This is in a block, so that `Mutex` lock is held for the shortest possible time.
        let maybe_allocator = {
            let mut allocators_guard = self.allocators.lock().unwrap();
            allocators_guard.pop()
        };

        // Panic if pool is empty. Should never happen if the pool was created with the correct `thread_count`.
        if let Some(allocator) = maybe_allocator {
            allocator.into_inner()
        } else {
            panic!("Tried to get an allocator from an empty `FixedSizeAllocatorPool`")
        }
    }

    /// Retrieve an [`Allocator`] from the pool, blocking until one becomes available if the pool is currentlyempty.
    ///
    /// Windows implementation.
    ///
    /// # Panics
    /// Panics if the underlying mutex is poisoned.
    #[cfg(target_os = "windows")]
    pub fn get(&self) -> Allocator {
        // Try to get an allocator from the pool.
        // If pool is empty, wait for notification that the pool isn't empty any more.
        // After receiving a notification, we must still check that pool is not empty,
        // (no `.pop().unwrap_unchecked()` here), because `Condvar` can produce spurious wakeups.
        let mut allocators_guard = self.allocators.lock().unwrap();
        loop {
            if let Some(allocator) = allocators_guard.pop() {
                return allocator.into_inner();
            }
            allocators_guard = self.available.wait(allocators_guard).unwrap();
        }
    }

    /// Add an [`Allocator`] to the pool.
    ///
    /// The `Allocator` is reset by this method, so it's ready to be re-used.
    ///
    /// # SAFETY
    /// The `Allocator` must have been created by a `FixedSizeAllocatorPool` (not `StandardAllocatorPool`).
    ///
    /// # Panics
    /// Panics if the underlying mutex is poisoned.
    pub(super) unsafe fn add(&self, allocator: Allocator) {
        let mut fixed_size_allocator = FixedSizeAllocator { allocator };
        fixed_size_allocator.reset();

        // This is in a block so that lock (`allocators_guard`) is released before notifying the `Condvar`.
        // This avoids waking up a thread, only for it to be immediately blocked again because the `Mutex`
        // is still locked.
        {
            let mut allocators_guard = self.allocators.lock().unwrap();
            allocators_guard.push(fixed_size_allocator);
        }

        // On Windows, notify waiting threads that an allocator is available (see Windows impl of `get`)
        #[cfg(target_os = "windows")]
        self.available.notify_one();
    }
}

/// Offset within the block where `RawTransferMetadata` is stored.
/// `ChunkFooter` sits immediately after it (filling the last `CHUNK_FOOTER_SIZE` bytes of the block).
/// This is also the offset of the end of the allocatable region, and (with the trailing
/// `RawTransferMetadata` slot added) the size of the `Uint8Array` shared with JS.
const RAW_METADATA_OFFSET: usize = ACTIVE_SIZE;

const _: () = {
    // `RAW_METADATA_OFFSET` is aligned for and has space for a `RawTransferMetadata`,
    // which ends at `BUFFER_SIZE`, immediately before the `ChunkFooter`
    assert!(RAW_METADATA_OFFSET.is_multiple_of(RAW_METADATA_ALIGN));
    assert!(RAW_METADATA_OFFSET + RAW_METADATA_SIZE == BUFFER_SIZE);
    assert!(BUFFER_SIZE == BLOCK_SIZE - CHUNK_FOOTER_SIZE);

    // `RawTransferMetadata` is aligned on `CURSOR_MIN_ALIGN`,
    // so the initial `cursor_ptr` is correctly aligned on `Arena::MIN_ALIGN` (`CURSOR_MIN_ALIGN`)
    assert!(RAW_METADATA_OFFSET.is_multiple_of(CURSOR_MIN_ALIGN));
};

/// Structure which wraps an [`Allocator`] with fixed size of 2 GiB - 16, and aligned on 4 GiB.
///
/// # Allocation strategy
///
/// The `Allocator` is created with [`Allocator::new_fixed_size`], which obtains memory directly from the system
/// (by reserving virtual memory on Linux and Windows, or via `System` allocator on other platforms),
/// bypassing any registered alternative global allocator (e.g. Mimalloc in linter). See its docs for details.
///
/// When a `FixedSizeAllocator` is dropped, its `Allocator` frees the memory, unless the buffer is currently
/// also held by JS. In that case, the memory is freed when JS garbage collector collects the buffer.
///
/// # Regions of the block
///
/// The `Allocator` uses a single block of `BLOCK_SIZE` (2 GiB - 16) bytes, aligned on 4 GiB.
///
/// On Linux and Windows, memory in the block is committed lazily. The `Arena`'s chunk covers only the committed part
/// at the end of the block, and grows downwards as more memory is committed.
/// On other platforms, the chunk is the whole block, minus the unused region at its start.
///
/// The first `MIN_CHUNK_START_OFFSET` bytes of the block are never part of the chunk, on any platform,
/// so nothing is ever allocated at the very start of the block.
///
/// The block is split up as follows:
///
/// ```txt
///                                                         WHOLE BLOCK - size 2 GiB - 16, aligned on 4 GiB
/// <-----------------------------------------------------> Block (`BLOCK_SIZE` bytes)
///
///                                                         ARENA
/// <->                                                     Unused (`MIN_CHUNK_START_OFFSET` bytes)
///    <--------------------------------------------------> Chunk (see above)
///    <---------------------------------------->           Allocatable region for AST (ends at offset `ACTIVE_SIZE`)
///                                              <--->      `RawTransferMetadata`
///                                                   <---> `ChunkFooter` (aligned on 16, last in block)
///
///                                                         BUFFER SENT TO JS
/// <------------------------------------------------>      Buffer sent to JS (`BUFFER_SIZE` bytes)
/// ```
///
/// The buffer sent to JS covers the unused region, the allocatable region, and `RawTransferMetadata`,
/// and stops there. `ChunkFooter` is not visible to JS.
///
/// The allocator's ID, and the flag which records whether the block is currently shared with JS,
/// are stored in the `ChunkFooter`.
struct FixedSizeAllocator {
    /// `Allocator` which utilizes part of the original allocation
    allocator: Allocator,
}

impl FixedSizeAllocator {
    /// Try to create a new [`FixedSizeAllocator`].
    ///
    /// Returns `Err` if memory allocation fails.
    fn try_new(id: u32) -> Result<Self, ()> {
        // Allocate the backing memory and create the `Allocator`
        let allocator = Allocator::new_fixed_size(id).ok_or(())?;

        // Check `CURSOR_MIN_ALIGN` is accurate. This check will be const-folded out.
        assert!(
            allocator.arena().min_align() == CURSOR_MIN_ALIGN,
            "Update `CURSOR_MIN_ALIGN` to match `Arena`'s `MIN_ALIGN`",
        );

        let mut fixed_size_allocator = Self { allocator };

        // Set cursor to the end of the allocatable region (= start of `RawTransferMetadata`)
        fixed_size_allocator.reset();

        Ok(fixed_size_allocator)
    }

    /// Reset this [`FixedSizeAllocator`].
    ///
    /// `Allocator::reset` would set cursor to the `ChunkFooter` (end of block). We override that and set cursor
    /// to before `RawTransferMetadata` instead, so future allocations don't overwrite the metadata regions.
    fn reset(&mut self) {
        // SAFETY: `Allocator` was created by `try_new` with at least one chunk.
        // `data_end_ptr()` returns the `ChunkFooter` pointer (= block_ptr + BLOCK_SIZE - CHUNK_FOOTER_SIZE),
        // so subtracting `RAW_METADATA_SIZE` gives the start of `RawTransferMetadata`,
        // which lies within the chunk, and is aligned to `Arena::MIN_ALIGN`.
        unsafe {
            let cursor_ptr = self.allocator.arena().data_end_ptr().sub(RAW_METADATA_SIZE);
            debug_assert!(cursor_ptr.addr().get().is_multiple_of(CURSOR_MIN_ALIGN));
            self.allocator.set_cursor_ptr(cursor_ptr);
        }
    }

    /// Unwrap a [`FixedSizeAllocator`] into the [`Allocator`] it contains.
    #[inline] // Because this function is a no-op
    fn into_inner(self) -> Allocator {
        self.allocator
    }
}
