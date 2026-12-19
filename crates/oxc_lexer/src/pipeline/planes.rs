use std::slice;

use oxc_simd::{BASELINE, Cpu, cpu_multiversion, cpu_version};

use crate::pipeline::{
    bitmap::{Bitmap, Bitmaps},
    classify::Planes,
};

/// The planes which `classify` fills in and the later stages refine, in a single allocation.
///
/// For each 64-byte block of source, the allocation holds 120 bytes:
/// - 64 bytes of `kinds`
/// - 8 bytes for each of the 7 bitmaps = 56 bytes total
///
/// All of `kinds` comes first, then `misc`, then the other bitmaps.
///
/// The allocation is aligned on 64, so `kinds` and `misc` are too.
/// This is beneficial because:
///
/// - [`classify`] writes `kinds` and [`compress`] reads it with vector loads and stores
///   of up to 64 bytes, which then never cross a cache line.
/// - [`misc_pre`] scans `misc` with vector loads ([`Bitmap::any`]).
///
/// The other bitmaps are only read and written a `u64` at a time, so they only need to be
/// aligned on 8.
///
/// Allocation is rounded up to a multiple of 64 bytes. This wastes at most 56 bytes.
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
            _ => blocks.max(self.block_capacity(BASELINE) * 2),
        };

        // Free the old allocation before making the new one, rather than reallocating.
        // Its contents are stale, so copying them would be wasted work, and the allocator
        // can reuse its space (in wasm linear memory, dlmalloc can coalesce it).
        // If the new allocation fails and unwinds, this also leaves the capacity as 0.
        self.memory = Box::default();

        // Can't overflow - `capacity` is less than twice the block count of a source slice
        let len = (capacity * 15).div_ceil(8);
        // SAFETY: an `Aligned64Bytes` of zeros is valid
        self.memory = unsafe { Box::new_zeroed_slice(len).assume_init() };

        debug_assert_eq!(self.block_capacity(BASELINE), capacity);
    }

    /// Get the number of 64-byte blocks of source which the planes hold.
    #[cpu_multiversion]
    #[inline(always)]
    fn block_capacity(&self, _cpu: impl Cpu) -> usize {
        // Exactly inverts `grow`'s `len = ceil(capacity * 15 / 8)`
        self.memory.len() * 8 / 15
    }

    /// Get the planes, for `classify` to fill in.
    #[cpu_multiversion]
    #[inline]
    pub fn as_planes(&mut self, cpu: impl Cpu) -> Planes<'_> {
        let capacity = self.block_capacity(cpu);

        let (kinds, bitmaps) = self.memory.split_at_mut(capacity);

        // SAFETY: an `Aligned64Bytes` is a `[u8; 64]` with no padding, and any byte is valid
        let kinds =
            unsafe { slice::from_raw_parts_mut(kinds.as_mut_ptr().cast::<[u8; 64]>(), capacity) };

        // `capacity` is `floor(len * 8 / 15)`, where `len` is the length of `self.memory`,
        // so `capacity * 15 <= len * 8`, and `capacity * 7 <= (len - capacity) * 8`,
        // which is the number of `u64`s which `bitmaps` holds
        debug_assert!(capacity * 7 <= bitmaps.len() * 8);

        // SAFETY: an `Aligned64Bytes` is 64 bytes aligned on 64, so it holds 8 `u64`s,
        // and any bits are a valid `u64`.
        // `bitmaps` holds at least `capacity * 7` `u64`s (see above).
        let words =
            unsafe { slice::from_raw_parts_mut(bitmaps.as_mut_ptr().cast::<u64>(), capacity * 7) };

        let (misc, words) = words.split_at_mut(capacity);
        let (token_start, words) = words.split_at_mut(capacity);
        let (word, words) = words.split_at_mut(capacity);
        let (keyword_initial, words) = words.split_at_mut(capacity);
        let (op_char, words) = words.split_at_mut(capacity);
        let (digit, dot) = words.split_at_mut(capacity);

        Planes { token_start, word, keyword_initial, op_char, digit, dot, misc, kinds }
    }

    /// Get the bitmaps, and `kinds` as bytes, for the stages after `classify`.
    #[cpu_multiversion]
    #[inline]
    pub fn as_bitmaps_and_kinds(&mut self, cpu: impl Cpu) -> (Bitmaps<'_>, &mut [u8]) {
        let Planes { token_start, word, keyword_initial, op_char, digit, dot, misc, kinds } =
            self.as_planes(cpu);

        let bitmaps = Bitmaps {
            token_start: Bitmap::new(token_start),
            word: Bitmap::new(word),
            keyword_initial: Bitmap::new(keyword_initial),
            op_char: Bitmap::new(op_char),
            digit: Bitmap::new(digit),
            dot: Bitmap::new(dot),
            misc: Bitmap::new(misc),
        };

        (bitmaps, kinds.as_flattened_mut())
    }
}
