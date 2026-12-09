//! Unit tests for `Arena`.

// Note: Only tests which require private types, fields, or methods should be in here.
// Anything that can just be tested via public API surface should be in `tests/arena/*`.

use std::alloc::Layout;

use super::{
    Arena, CHUNK_FOOTER_SIZE, DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER,
    MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER,
    bumpalo_alloc::Alloc as BumpaloAlloc,
    create::{OVERHEAD, TYPICAL_PAGE_SIZE},
};

// Uses private `DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER`, `MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER`, `OVERHEAD`,
// and `TYPICAL_PAGE_SIZE`
#[test]
fn allocated_and_used_bytes() {
    fn chunk_count<const MIN_ALIGN: usize>(b: &mut Arena<MIN_ALIGN>) -> usize {
        b.iter_allocated_chunks().count()
    }

    // Each new chunk is sized to twice the previous chunk's allocatable space, up to
    // `MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER`, rounded up to a page boundary (after accounting for
    // `OVERHEAD` = 16-byte malloc overhead + footer).
    // Mirrors the formula in `Arena::new_chunk`.
    const fn next_chunk_size(prev: usize) -> usize {
        let grown = if 2 * prev < MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER {
            2 * prev
        } else {
            MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER
        };
        let raw = grown + OVERHEAD;
        let aligned = (raw + TYPICAL_PAGE_SIZE - 1) & !(TYPICAL_PAGE_SIZE - 1);
        aligned - OVERHEAD
    }
    const SECOND_CHUNK: usize = next_chunk_size(DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER);
    const THIRD_CHUNK: usize = next_chunk_size(SECOND_CHUNK);

    let mut b = Arena::new();

    // Empty arena owns no chunks
    assert_eq!(b.allocated_bytes(), 0);
    assert_eq!(b.used_bytes(), 0);
    assert_eq!(chunk_count(&mut b), 0);

    // First allocation creates the first chunk
    b.alloc(0u8);
    assert_eq!(b.allocated_bytes(), DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER);
    assert_eq!(b.used_bytes(), 1);
    assert_eq!(chunk_count(&mut b), 1);

    // Reset with a single chunk: The chunk is retained (capacity unchanged), but the cursor is reset
    b.reset();
    assert_eq!(b.allocated_bytes(), DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER);
    assert_eq!(b.used_bytes(), 0);
    assert_eq!(chunk_count(&mut b), 1);

    // Allocations that fit in the current chunk don't grow the allocated total, but do grow `used_bytes`
    let small = Layout::from_size_align(64, 1).unwrap();
    b.alloc_layout(small);
    b.alloc_layout(small);
    assert_eq!(b.allocated_bytes(), DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER);
    assert_eq!(b.used_bytes(), small.size() * 2);
    assert_eq!(chunk_count(&mut b), 1);

    // A request which cannot be served in first chunk forces creation of a second chunk.
    // Chunk 1 is retired with its current `used_bytes` (`2 * 64`); chunk 2 holds the `big` allocation.
    let big = Layout::from_size_align(DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER, 1).unwrap();
    b.alloc_layout(big);
    let two_chunks = b.allocated_bytes();
    assert_eq!(two_chunks, DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER + SECOND_CHUNK);
    assert_eq!(b.used_bytes(), small.size() * 2 + big.size());
    assert_eq!(chunk_count(&mut b), 2);

    // A request larger than every chunk seen so far forces a third chunk.
    // (The previous `big` allocation might fit alongside another `big` in chunk 2,
    // so use something definitely too big to fit anywhere existing.)
    let huge = Layout::from_size_align(DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER * 2, 1).unwrap();
    b.alloc_layout(huge);
    let three_chunks = b.allocated_bytes();
    assert_eq!(three_chunks, DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER + SECOND_CHUNK + THIRD_CHUNK);
    assert_eq!(b.used_bytes(), small.size() * 2 + big.size() + huge.size());
    assert_eq!(chunk_count(&mut b), 3);

    // `reset` with multiple chunks keeps the oldest chunk as the current chunk, and the others as spare.
    // `allocated_bytes` counts the spare chunks too.
    b.reset();
    assert_eq!(b.allocated_bytes(), three_chunks);
    assert_eq!(b.used_bytes(), 0);
    assert_eq!(chunk_count(&mut b), 1);

    // The same allocations take the spare chunks again, in the same order
    b.alloc_layout(small);
    b.alloc_layout(small);
    b.alloc_layout(big);
    b.alloc_layout(huge);
    assert_eq!(b.allocated_bytes(), three_chunks);
    assert_eq!(chunk_count(&mut b), 3);

    // A smaller round leaves spare chunks unused, and the next `reset` frees them
    b.reset();
    b.alloc_layout(small);
    b.reset();
    assert_eq!(b.allocated_bytes(), DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER);
    b.alloc_layout(small);
    b.alloc_layout(small);
    b.alloc_layout(big);
    assert_eq!(b.allocated_bytes(), DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER + SECOND_CHUNK);
}

// Chunk footer addresses of the arena's chunks, oldest first.
fn chunk_addrs<const MIN_ALIGN: usize>(b: &Arena<MIN_ALIGN>) -> Vec<usize> {
    let mut addrs = vec![];
    let mut next_footer_ptr = b.current_chunk_footer_ptr.get();
    while let Some(footer_ptr) = next_footer_ptr {
        addrs.push(footer_ptr.addr().get());
        // SAFETY: `footer_ptr` always points to a valid `ChunkFooter`
        next_footer_ptr = unsafe { footer_ptr.as_ref() }.previous_chunk_footer_ptr.get();
    }
    addrs.reverse();
    addrs
}

#[test]
fn reset_reuses_chunks() {
    fn workload<const MIN_ALIGN: usize>(b: &Arena<MIN_ALIGN>) {
        let small = Layout::from_size_align(64, 1).unwrap();
        for i in 0..10_000 {
            b.alloc_layout(small);
            if i % 1000 == 0 {
                // An allocation bigger than any grown chunk gets a chunk of its own
                b.alloc_layout(
                    Layout::from_size_align(MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER * 3, 8).unwrap(),
                );
            }
        }
    }

    let mut b = Arena::new();
    workload(&b);
    let chunks = chunk_addrs(&b);
    assert!(chunks.len() > 10);

    // Every later round of the same work runs in the same chunks, so it allocates no new chunk
    for _ in 0..3 {
        b.reset();
        workload(&b);
        assert_eq!(chunk_addrs(&b), chunks);
    }
}

// Sizes of the arena's chunks without footer, oldest first.
// Uses private `CHUNK_FOOTER_SIZE`.
fn chunk_sizes<const MIN_ALIGN: usize>(b: &Arena<MIN_ALIGN>) -> Vec<usize> {
    let mut sizes = vec![];
    let mut next_footer_ptr = b.current_chunk_footer_ptr.get();
    while let Some(footer_ptr) = next_footer_ptr {
        // SAFETY: `footer_ptr` always points to a valid `ChunkFooter`
        let footer = unsafe { footer_ptr.as_ref() };
        sizes.push(footer.layout.size() - CHUNK_FOOTER_SIZE);
        next_footer_ptr = footer.previous_chunk_footer_ptr.get();
    }
    sizes.reverse();
    sizes
}

// Uses private `DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER` and `MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER`
#[test]
fn chunk_growth_is_capped() {
    let b = Arena::new();

    // Chunks double in size up to `MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER`, and then stay at that size
    let small = Layout::from_size_align(64, 1).unwrap();
    for _ in 0..10_000 {
        b.alloc_layout(small);
    }
    let sizes = chunk_sizes(&b);
    assert_eq!(sizes[0], DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER);
    assert!(sizes.len() > 3);
    assert!(sizes.iter().all(|&size| size <= MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER));
    assert_eq!(sizes.last(), Some(&MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER));
    // Unused capacity is at most the free space in the last chunk, plus what each chunk left at
    // its end because the next allocation did not fit
    assert!(
        b.allocated_bytes() - b.used_bytes()
            < MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER + sizes.len() * small.size()
    );

    // A bigger allocation gets a chunk of its own size, and the chunk after it is capped again
    let big = Layout::from_size_align(MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER * 4, 1).unwrap();
    b.alloc_layout(big);
    let medium = Layout::from_size_align(MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER, 1).unwrap();
    b.alloc_layout(medium);
    let sizes = chunk_sizes(&b);
    assert!(sizes[sizes.len() - 2] >= big.size());
    assert_eq!(sizes[sizes.len() - 1], MAX_GROWN_CHUNK_SIZE_WITHOUT_FOOTER);
}

// Uses private `bumpalo_alloc` module
#[test]
fn test_realloc() {
    unsafe {
        const CAPACITY: usize = DEFAULT_CHUNK_SIZE_WITHOUT_FOOTER;
        let mut b = Arena::<1>::with_min_align_and_capacity(CAPACITY);

        // `realloc` doesn't shrink allocations that aren't "worth it"
        let layout = Layout::from_size_align(100, 1).unwrap();
        let p = b.alloc_layout(layout);
        let q = (&b).realloc(p, layout, 51).unwrap();
        assert_eq!(p, q);
        b.reset();

        // `realloc` will shrink allocations that are "worth it"
        let layout = Layout::from_size_align(100, 1).unwrap();
        let p = b.alloc_layout(layout);
        let q = (&b).realloc(p, layout, 50).unwrap();
        assert_ne!(p, q);
        b.reset();

        // `realloc` will reuse the last allocation when growing
        let layout = Layout::from_size_align(10, 1).unwrap();
        let p = b.alloc_layout(layout);
        let q = (&b).realloc(p, layout, 11).unwrap();
        assert_eq!(q.as_ptr().addr(), p.as_ptr().addr() - 1);
        b.reset();

        // `realloc` will allocate a new chunk when growing the last allocation, if need be
        let layout = Layout::from_size_align(1, 1).unwrap();
        let p = b.alloc_layout(layout);
        let q = (&b).realloc(p, layout, CAPACITY + 1).unwrap();
        assert_ne!(q.as_ptr().addr(), p.as_ptr().addr() - CAPACITY);
        b.reset();

        // `realloc` will allocate and copy when reallocating anything that wasn't the last allocation
        let layout = Layout::from_size_align(1, 1).unwrap();
        let p = b.alloc_layout(layout);
        let _ = b.alloc_layout(layout);
        let q = (&b).realloc(p, layout, 2).unwrap();
        assert_ne!(q.as_ptr().addr(), p.as_ptr().addr() - 1);
        b.reset();
    }
}

// Uses our private `bumpalo_alloc` module
#[test]
fn invalid_read() {
    let mut b = &Arena::new();

    unsafe {
        let l1 = Layout::from_size_align(12000, 4).unwrap();
        let p1 = BumpaloAlloc::alloc(&mut b, l1).unwrap();

        let l2 = Layout::from_size_align(1000, 4).unwrap();
        BumpaloAlloc::alloc(&mut b, l2).unwrap();

        let p1 = b.realloc(p1, l1, 24000).unwrap();
        let l3 = Layout::from_size_align(24000, 4).unwrap();
        b.realloc(p1, l3, 48000).unwrap();
    }
}
