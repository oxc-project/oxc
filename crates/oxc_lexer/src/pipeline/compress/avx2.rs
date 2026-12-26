use std::{iter, sync::OnceLock};

use oxc_simd::{Avx2, Vec128, Vec256, VecData128, cpu_version};

use crate::pipeline::{bitmap::Bitmap, coalesce::VECTOR_BLOCKS, kinds::Kinds};

use super::simd::{STAGE_BLOCKS, Stage};

/// For each value of a byte, 32 zeros, the offsets of its set bits, then 8s. A row is a cache line.
#[repr(C, align(64))]
struct Rows([[u8; 64]; 256]);

impl Rows {
    /// Built on first use, so that it doesn't add 16 KB to the binary.
    #[cpu_version(Generic)]
    #[inline]
    fn get() -> &'static Self {
        static ROWS: OnceLock<Box<Rows>> = OnceLock::new();
        ROWS.get_or_init(Self::new)
    }

    #[cpu_version(Generic)]
    fn new() -> Box<Self> {
        let mut rows = Box::new(Self([[0; 64]; 256]));
        for (byte, row) in rows.0.iter_mut().enumerate() {
            row[32..].fill(8);
            for (slot, bit) in (0..8).filter(|bit| (byte >> bit) & 1 != 0).enumerate() {
                row[32 + slot] = bit;
            }
        }
        rows
    }

    /// The 32 bytes from `offset` on.
    ///
    /// # SAFETY
    ///
    /// `offset` must be at most `255 * 64 + 32`.
    #[cpu_version(Avx2)]
    #[inline(always)]
    unsafe fn read(&self, offset: usize, cpu: Avx2) -> Vec256<Avx2> {
        // SAFETY: the caller guarantees that these 32 bytes lie in the table.
        unsafe { Vec256::load_unaligned(self.0.as_ptr().cast::<u8>().add(offset), cpu) }
    }
}

/// Offsets into [`Rows`], as `u16`s: for the 4 even bytes of each block's mask, then the odd ones.
pub(super) type RowOffsets = [[[u8; 8]; STAGE_BLOCKS]; 2];

/// Stage the tokens which start in the blocks `first..end`, and return their count.
#[cpu_version(Avx2)]
#[inline(never)]
pub(super) fn stage_tokens_avx2(
    token_start: Bitmap,
    kinds: Kinds,
    first: usize,
    end: usize,
    stage: &mut Stage,
    cpu: Avx2,
) -> usize {
    // Each block needs 64 kinds and 64 slots.
    assert!(first <= end && end <= kinds.len() / 64 && end - first <= STAGE_BLOCKS);
    let blocks = end - first;
    // Goes by 4 blocks, so it may read up to 3 of the spare ones.
    let masks = token_start.blocks(first, blocks.next_multiple_of(VECTOR_BLOCKS));
    let Stage { starts, kinds: staged_kinds, row_offsets: [even, odd] } = stage;
    let groups = iter::zip(
        even.as_flattened_mut().as_chunks_mut::<32>().0,
        odd.as_flattened_mut().as_chunks_mut::<32>().0,
    );
    for ([a, b, c, d], (even, odd)) in iter::zip(masks.as_chunks::<VECTOR_BLOCKS>().0, groups) {
        let masks = Vec256::read_unaligned(&[a.get(), b.get(), c.get(), d.get()], cpu);
        let [even_offsets, odd_offsets] = find_rows(masks, cpu);
        even_offsets.write_unaligned(even);
        odd_offsets.write_unaligned(odd);
    }

    let rows = Rows::get();
    let mut staged = 0;
    // Where the block starts, relative to the first one.
    let mut base = Vec256::zero(cpu);
    let row_offsets = iter::zip(even, odd);
    for (block, (mask, (even, odd))) in iter::zip(&masks[..blocks], row_offsets).enumerate() {
        let mask = mask.get();
        let count = mask.count_ones() as usize;
        // A byte's row adds 0 to the tokens before it, their bit to those in it, and 8 to the rest.
        let mut offsets = Vec256::zero(cpu);
        // Reading 4 offsets at once is a little faster than one by one.
        for four in [u64::from_le_bytes(*even), u64::from_le_bytes(*odd)] {
            for i in 0..4 {
                // SAFETY: find_rows gave these, of which the largest is 255 * 64 + 32.
                let row = unsafe { rows.read((four >> (16 * i)) as usize & 0xffff, cpu) };
                offsets = offsets.add_u8(row);
            }
        }
        // SAFETY: the block's kinds were checked. Blocks stage at most 64, so it has 64 slots.
        // The upper half's tokens go after the lower half's, which are at most 32.
        unsafe {
            let kinds = kinds.as_ptr().add((first + block) * 64);
            let starts = starts.as_mut_ptr().add(staged);
            let staged_kinds = staged_kinds.as_mut_ptr().add(staged);
            stage_32(offsets, base, kinds, starts, staged_kinds, cpu);
            if count > 32 {
                let lower = (mask as u32).count_ones() as usize;
                let offsets = upper_offsets(rows, (mask >> 32) as u32, cpu);
                stage_32(offsets, base, kinds, starts.add(lower), staged_kinds.add(lower), cpu);
            }
        }
        staged += count;
        base = base.add_u16(64);
    }
    staged
}

/// Where the tokens in the upper half of a block start.
#[cpu_version(Avx2)]
#[inline(always)]
fn upper_offsets(rows: &Rows, mask: u32, cpu: Avx2) -> Vec256<Avx2> {
    let mut offsets = Vec256::splat(32, cpu);
    let mut before = 0;
    for byte in mask.to_le_bytes() {
        // SAFETY: before is at most 24, the bits of the 3 bytes before the last.
        offsets = offsets.add_u8(unsafe { rows.read(usize::from(byte) * 64 + 32 - before, cpu) });
        before += byte.count_ones() as usize;
    }
    offsets
}

/// Where to read each byte's row: at 32, less 1 for each token before the byte. Even bytes first.
#[cpu_version(Avx2)]
#[inline(always)]
fn find_rows(masks: Vec256<Avx2>, cpu: Avx2) -> [Vec256<Avx2>; 2] {
    static BIT_COUNTS: VecData128 =
        VecData128::from_bytes([0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4]);
    let bit_counts = Vec256::splat_v128(BIT_COUNTS.read(cpu));
    let low_counts = bit_counts.shuffle_u8s(masks & 0x0f);
    let counts = low_counts.add_u8(bit_counts.shuffle_u8s(masks.shr_u16::<4>() & 0x0f));
    // How many tokens of the block start before each byte.
    let mut before = counts.shl_u64::<8>();
    before = before.add_u8(before.shl_u64::<8>());
    before = before.add_u8(before.shl_u64::<16>());
    before = before.add_u8(before.shl_u64::<32>());
    // After 32 tokens, only the row's zeros are read.
    let from = Vec256::splat(32, cpu).saturating_sub_u8(before);
    let low = Vec256::splat_u16(0xff, cpu);
    [
        (masks & low).shl_u16::<6>().add_u16(from & low),
        (masks & !low).shr_u16::<2>().add_u16(from.shr_u16::<8>()),
    ]
}

/// Stage the tokens at 32 offsets in a block. If it has fewer, the other slots get junk.
///
/// # SAFETY
///
/// `kinds` must be valid for reading 64 bytes, `starts` and `staged_kinds` for writing 32 slots.
#[cpu_version(Avx2)]
#[inline(always)]
unsafe fn stage_32(
    offsets: Vec256<Avx2>,
    base: Vec256<Avx2>,
    kinds: *const u8,
    starts: *mut u16,
    staged_kinds: *mut u8,
    cpu: Avx2,
) {
    // SAFETY: the caller guarantees it.
    unsafe {
        let quarter = |i: usize| {
            Vec256::shuffle_v128(Vec128::load_unaligned(kinds.add(16 * i), cpu), offsets)
        };
        // The quarter is in bits 4 and 5 of an offset, and blend goes by the top bit.
        let (bit4, bit5) = (offsets.shl_u16::<3>(), offsets.shl_u16::<2>());
        let lower = quarter(0).blend(quarter(1), bit4);
        let upper = quarter(2).blend(quarter(3), bit4);
        let (low, high) = offsets.into_halves();
        Vec256::widen_u8_to_u16(low).add_u16(base).store_unaligned(starts.cast::<u8>());
        let high_starts = Vec256::widen_u8_to_u16(high).add_u16(base);
        high_starts.store_unaligned(starts.add(16).cast::<u8>());
        lower.blend(upper, bit5).store_unaligned(staged_kinds);
    }
}
