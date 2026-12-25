use std::slice;

use oxc_simd::{BASELINE, Cpu, cpu_multiversion, cpu_version};

use crate::pipeline::bitmap::{Bitmap, Bitmaps};

/// The planes which `classify` fills in and the later stages refine, in a single allocation.
///
/// For each 64-byte block of source, the allocation holds 128 bytes:
/// - 64 bytes of `kinds`
/// - 8 bytes for each of the 7 bitmaps, and 8 unused = 64 bytes total
///
/// All of `kinds` comes first, then `misc`, then the other bitmaps.
///
/// The allocation is aligned on 64, so `kinds` and `misc` are too.
/// This is beneficial because:
///
/// - [`classify`] writes `kinds` and [`compress`] reads it with vector loads and stores
///   of up to 64 bytes, which then never cross a cache line.
/// - [`misc_pre`] looks for the nonzero blocks of `misc` with vector loads
///   ([`Bitmap::nonzero_blocks`]).
///
/// The other bitmaps are only read and written a `u64` at a time, so they only need to be
/// aligned on 8.
///
/// [`classify`]: super::classify::classify
/// [`compress`]: super::compress::compress
/// [`misc_pre`]: super::misc::misc_pre
#[derive(Default)]
pub(super) struct OwnedPlanes {
    memory: Box<[Aligned64Bytes]>,
}

/// The unit which [`OwnedPlanes`] allocates in - 64 bytes, aligned on 64.
#[repr(C, align(64))]
struct Aligned64Bytes([u8; 64]);

impl OwnedPlanes {
    /// Grow the planes to hold at least `blocks` blocks, if they're too small.
    #[cpu_multiversion]
    #[inline(always)]
    pub fn ensure_capacity(&mut self, blocks: usize, cpu: impl Cpu) {
        if self.block_capacity(cpu) < blocks {
            self.grow(blocks);
        }
    }

    /// Replace the planes with zeroed ones holding at least `blocks` blocks.
    #[cpu_version(Generic)]
    #[cold]
    #[inline(never)]
    fn grow(&mut self, blocks: usize) {
        // On wasm32, allocate exactly `blocks` blocks, because linear memory never shrinks
        // once grown. On other platforms, at least double the size, so a reused `Lexer`
        // doesn't reallocate every time it gets a source a bit longer than any before.
        let capacity = cfg_select! {
            target_arch = "wasm32" => blocks,
            _ => spread_bitmaps(blocks.max(self.block_capacity(BASELINE) * 2)),
        };

        // Free the old allocation before making the new one, rather than reallocating.
        // Its contents are stale, so copying them would be wasted work, and the allocator
        // can reuse its space (in wasm linear memory, dlmalloc can coalesce it).
        // If the new allocation fails and unwinds, this also leaves the capacity as 0.
        self.memory = Box::default();

        // Can't overflow - `capacity` is less than twice the block count of a source slice
        let len = capacity * 2;
        // SAFETY: an `Aligned64Bytes` of zeros is valid
        self.memory = unsafe { Box::new_zeroed_slice(len).assume_init() };

        debug_assert_eq!(self.block_capacity(BASELINE), capacity);
    }

    /// Get the number of 64-byte blocks of source which the planes hold.
    #[cpu_multiversion]
    #[inline(always)]
    fn block_capacity(&self, _cpu: impl Cpu) -> usize {
        self.memory.len() / 2
    }

    /// Get the first `blocks` blocks of the bitmaps and of `kinds`.
    #[cpu_multiversion]
    #[inline(always)]
    pub fn as_bitmaps_and_kinds(
        &mut self,
        blocks: usize,
        cpu: impl Cpu,
    ) -> (Bitmaps<'_>, &mut [[u8; 64]]) {
        let capacity = self.block_capacity(cpu);

        assert!(blocks <= capacity);
        let memory = self.memory.as_mut_ptr();

        // SAFETY: `memory` starts with `capacity` elements of kinds, of which these are `blocks`.
        // An `Aligned64Bytes` is a `[u8; 64]` with no padding, and any byte is valid.
        let kinds = unsafe { slice::from_raw_parts_mut(memory.cast::<[u8; 64]>(), blocks) };

        // SAFETY: `capacity` more elements follow, which are 64 bytes aligned on 64, so they hold
        // `capacity * 8` `u64`s, and any bits are a valid `u64`. Each `index` is below 7 and used
        // once, so the slices of `blocks <= capacity` `u64`s are inside and don't overlap.
        let bitmap = |index: usize| unsafe {
            let first = memory.add(capacity).cast::<u64>().add(index * capacity);
            Bitmap::new(slice::from_raw_parts_mut(first, blocks))
        };

        let bitmaps = Bitmaps {
            misc: bitmap(0),
            token_start: bitmap(1),
            word: bitmap(2),
            keyword_initial: bitmap(3),
            op_char: bitmap(4),
            digit_dot: bitmap(5),
            opener: bitmap(6),
        };
        (bitmaps, kinds)
    }
}

/// Round up `capacity` so that the bitmaps are an odd multiple of 512 bytes apart.
///
/// The same block of all the bitmaps is then in different sets of an L1 cache with 4096-byte ways.
/// If they were about a multiple of 4096 bytes apart, they'd evict each other.
/// Small bitmaps don't, so they stay as they are.
#[cfg(not(target_arch = "wasm32"))]
#[cpu_version(Generic)]
fn spread_bitmaps(capacity: usize) -> usize {
    if capacity <= 256 { capacity } else { (capacity.div_ceil(64) | 1) * 64 }
}
