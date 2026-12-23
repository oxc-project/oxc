use std::{
    mem::{MaybeUninit, offset_of},
    ptr,
};

use oxc_simd::{Cpu, CpuSimd, DynCpu, Vec128, Vec256, VecData128, VecData256, cpu_multiversion};
use oxc_span::Span;

use crate::token::tk;

use crate::pipeline::{
    bitmap::Bitmap,
    find::hits64,
    kinds::{Kinds, NOT_OUTPUT},
};

use super::{
    pair_luts::{PairLuts, get_pair_luts},
    write_token,
};

/// How many blocks are staged at a time.
const STAGE_BLOCKS: usize = 32;

/// A slot for a token at each byte of these blocks, and 64 more, as vectors go past the last token.
const STAGE_SLOTS: usize = STAGE_BLOCKS * 64 + 64;

/// The tokens which start in up to [`STAGE_BLOCKS`] blocks, including trivia.
#[repr(C)]
pub struct Stage {
    /// Where the tokens start, relative to the first of the blocks.
    starts: [u16; STAGE_SLOTS],
    kinds: [u8; STAGE_SLOTS],
}

impl Stage {
    pub const fn new() -> Self {
        Self { starts: [0; STAGE_SLOTS], kinds: [0; STAGE_SLOTS] }
    }
}

/// For each 8-bit mask, the shuffle control which gathers those of 8 kinds whose bit is set.
static KEPT_KINDS: [VecData128; 256] = {
    let mut controls = [VecData128::from_bytes([0x80; 16]); 256];
    let mut mask = 0;
    while mask < 256 {
        let (mut token, mut kept) = (0, 0);
        while token < 8 {
            if mask & (1 << token) != 0 {
                controls[mask].as_bytes_mut()[kept] = token as u8;
                kept += 1;
            }
            token += 1;
        }
        mask += 1;
    }
    controls
};

/// For each 4-bit mask, the shuffle control which turns 5 starts into the spans of its tokens.
static KEPT_SPANS: [VecData256; 16] = {
    let mut controls = [VecData256::from_bytes([0x80; 32]); 16];
    let mut mask = 0;
    while mask < 16 {
        let (mut token, mut kept) = (0, 0);
        while token < 4 {
            if mask & (1 << token) != 0 {
                let control = controls[mask].as_bytes_mut();
                control[8 * kept] = 2 * token as u8;
                control[8 * kept + 1] = 2 * token as u8 + 1;
                control[8 * kept + 4] = 2 * token as u8 + 2;
                control[8 * kept + 5] = 2 * token as u8 + 3;
                kept += 1;
            }
            token += 1;
        }
        mask += 1;
    }
    controls
};

/// Fill `spans` and `sig_kinds` with the tokens that aren't trivia, and return their count.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn write_tokens_simd(
    src_len: usize,
    token_start: Bitmap,
    kinds: Kinds,
    stage: &mut Stage,
    spans: &mut [MaybeUninit<Span>],
    sig_kinds: &mut [MaybeUninit<u8>],
    cpu: impl CpuSimd,
) -> usize {
    let block_count = src_len.div_ceil(64);
    let mut written = 0;
    // A stage's last token ends where the next stage's first starts, so it's written then.
    let (mut start, mut kind) = (0, tk!(Whitespace));
    for first in (0..block_count).step_by(STAGE_BLOCKS) {
        let end = (first + STAGE_BLOCKS).min(block_count);
        let staged = stage_tokens(token_start, kinds, first, end, stage, cpu);
        let Some(last) = staged.checked_sub(1) else { continue };
        let base = (first * 64) as u32;
        let next = base + u32::from(stage.starts[0]);
        written += write_token(Span::new(start, next), kind, written, spans, sig_kinds);
        (start, kind) = (base + u32::from(stage.starts[last]), stage.kinds[last]);
        let (spans, sig_kinds) = (&mut spans[written..], &mut sig_kinds[written..]);
        written += write_staged(stage, last, base, spans, sig_kinds, cpu);
    }
    written + write_token(Span::new(start, src_len as u32), kind, written, spans, sig_kinds)
}

/// Stage the tokens which start in the blocks `first..end`, and return their count.
#[cpu_multiversion]
#[inline(never)]
fn stage_tokens(
    token_start: Bitmap,
    kinds: Kinds,
    first: usize,
    end: usize,
    stage: &mut Stage,
    cpu: impl CpuSimd,
) -> usize {
    // Each block needs 64 kinds and 64 slots.
    assert!(first <= end && end <= kinds.len() / 64 && end - first <= STAGE_BLOCKS);
    // SAFETY: the kinds of the blocks from first on were checked.
    let mut kinds = unsafe { kinds.as_ptr().add(first * 64) };
    // One pointer for both tables, and one for both arrays, so that the loop needs no stack slots.
    let luts = ptr::from_ref(get_pair_luts()).cast::<u8>();
    let stage = ptr::from_mut(stage).cast::<u8>();

    let mut staged = 0;
    // The position of the next 16 bytes.
    let mut base = Vec256::zero(cpu);
    for mask in token_start.blocks(first, end - first) {
        let mask = mask.get();
        let block_kinds = kinds;
        // SAFETY: this block's kinds were checked, so it's at most the end of the last one's.
        kinds = unsafe { kinds.add(64) };
        if mask == 0 {
            base = base.add_u16(64);
            continue;
        }
        let (before, byte_counts) = count_tokens(mask, cpu);
        let slots = [staged, staged + before[1], staged + before[2], staged + before[3]];
        // Where in each quarter its tokens start
        let mut offsets = [Vec128::zero(cpu); 4];
        for quarter in 0..4 {
            let bits = mask >> (16 * quarter);
            let low = (bits & 0xff) as usize;
            let low_count = match DynCpu::from(cpu) {
                DynCpu::Avx2(_) => low.count_ones() as usize,
                _ => (byte_counts >> (16 * quarter)) as usize & 0xff,
            };
            // The high byte's row of 32 bytes in lutpad, from 8 - low_count on.
            let row = (32 * ((bits >> 8) & 0xff) as usize).wrapping_sub(low_count);
            // SAFETY: low_count is at most 8, so these 16 bytes lie in the row.
            offsets[quarter] = unsafe {
                let low = luts.add(8 * low).cast::<[u8; 8]>();
                let high = luts.wrapping_add(row).wrapping_add(offset_of!(PairLuts, lutpad) + 8);
                Vec128::read_low_unaligned(&*low, cpu) | Vec128::load_unaligned(high, cpu)
            };
        }
        // All stores to one array follow each other, which lets the CPU merge them.
        for quarter in 0..4 {
            let quarter_starts = Vec256::widen_u8_to_u16(offsets[quarter]).add_u16(base);
            // SAFETY: no more tokens are staged than there are bytes before the quarter, which leaves it
            // 16 slots.
            unsafe { quarter_starts.store_unaligned(stage.add(2 * slots[quarter])) };
            base = base.add_u16(16);
        }
        for quarter in 0..4 {
            // SAFETY: the block's kinds were checked, and the quarter has 16 slots.
            unsafe {
                let quarter_kinds = Vec128::load_unaligned(block_kinds.add(quarter * 16), cpu);
                let to = stage.add(offset_of!(Stage, kinds) + slots[quarter]);
                quarter_kinds.shuffle_u8s(offsets[quarter]).store_unaligned(to);
            }
        }
        staged += before[4];
    }
    staged
}

/// Set bits of `mask` before each 16 bits and in total, then in each byte, except with AVX2.
#[cpu_multiversion]
#[inline(always)]
fn count_tokens(mask: u64, cpu: impl Cpu) -> ([usize; 5], u64) {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(_) => {
            let count = |mask: u64| mask.count_ones() as usize;
            let before = [
                0,
                count(mask & 0xffff),
                count(mask & 0xffff_ffff),
                count(mask << 16),
                count(mask),
            ];
            (before, 0)
        }
        _ => {
            // Neon has no instruction to count bits in general registers.
            let x = mask - ((mask >> 1) & 0x5555_5555_5555_5555);
            let x = (x & 0x3333_3333_3333_3333) + ((x >> 2) & 0x3333_3333_3333_3333);
            let byte_counts = (x + (x >> 4)) & 0x0f0f_0f0f_0f0f_0f0f;
            let sums = byte_counts.wrapping_mul(0x0101_0101_0101_0101);
            let sum = |byte: usize| (sums >> (8 * byte)) as usize & 0xff;
            ([0, sum(1), sum(3), sum(5), sum(7)], byte_counts)
        }
    }
}

/// Write the first `count` staged tokens that aren't trivia. One more must be staged after them.
#[cpu_multiversion]
#[inline(never)]
fn write_staged(
    stage: &mut Stage,
    count: usize,
    base: u32,
    spans: &mut [MaybeUninit<Span>],
    sig_kinds: &mut [MaybeUninit<u8>],
    cpu: impl CpuSimd,
) -> usize {
    // Slots are written 8 at a time.
    assert!(count + 8 <= spans.len().min(sig_kinds.len()));
    // Trivia fills up the last group, so that it's like the others.
    stage.kinds[count..][..64].fill(tk!(Whitespace));
    let groups = &stage.kinds.as_chunks::<64>().0[..count.div_ceil(64)];
    let starts = stage.starts.as_ptr();
    let (spans, sig_kinds) = (spans.as_mut_ptr(), sig_kinds.as_mut_ptr().cast::<u8>());

    let mut written = 0;
    // Writing 16 at a time is faster on AVX2, and slower in WebAssembly.
    let step = if matches!(DynCpu::from(cpu), DynCpu::Avx2(_)) { 16 } else { 8 };
    for (g, group) in groups.iter().enumerate() {
        let mut keep = !hits64(group, &NOT_OUTPUT, [], cpu);
        // The last group may have only a few tokens, which are all there are in a short source.
        for i in (0..(count - 64 * g).min(64)).step_by(step) {
            // SAFETY: all the tokens from count on are trivia, so at most count tokens are written
            // before each 8, and there are 8 slots more. The groups are in the first 64 *
            // STAGE_BLOCKS slots of the stage, and it has 64 more, so 20 starts can be read.
            unsafe {
                let (starts, group) = (starts.add(64 * g + i), group.as_ptr().add(i));
                let (spans, sig_kinds) = (spans.add(written), sig_kinds.add(written));
                let mut kept = write_8(starts, group, keep as u8, base, spans, sig_kinds, cpu);
                if step == 16 {
                    let (starts, group, keep) = (starts.add(8), group.add(8), (keep >> 8) as u8);
                    let (spans, sig_kinds) = (spans.add(kept), sig_kinds.add(kept));
                    kept += write_8(starts, group, keep, base, spans, sig_kinds, cpu);
                }
                written += kept;
            }
            keep >>= step;
        }
    }
    written
}

/// Write those of 8 staged tokens whose bit is set in `mask`. Returns how many.
///
/// # SAFETY
///
/// `starts` must be valid for reading 12 `u16`s, `kinds` for reading 8 bytes, and `spans` and
/// `sig_kinds` for writing 8 elements.
#[cpu_multiversion]
#[inline(always)]
unsafe fn write_8(
    starts: *const u16,
    kinds: *const u8,
    mask: u8,
    base: u32,
    spans: *mut MaybeUninit<Span>,
    sig_kinds: *mut u8,
    cpu: impl CpuSimd,
) -> usize {
    let mask = mask as usize;
    let (low, high) = (mask & 0xf, mask >> 4);
    let low_count = count4(low, cpu);
    // SAFETY: the caller guarantees it.
    unsafe {
        write_spans(starts, low, base, spans, cpu);
        write_spans(starts.add(4), high, base, spans.add(low_count), cpu);
        let kinds = Vec128::load_low_unaligned(kinds, cpu);
        kinds.shuffle_u8s(KEPT_KINDS[mask].read(cpu)).store_low_unaligned(sig_kinds);
    }
    match DynCpu::from(cpu) {
        DynCpu::Avx2(_) => mask.count_ones() as usize,
        _ => low_count + count4(high, cpu),
    }
}

/// Write the spans of those of the 4 tokens at `starts` whose bit is set in `mask`.
///
/// # SAFETY
///
/// `starts` must be valid for reading 8 `u16`s, and `spans` for writing 4 spans.
#[cpu_multiversion]
#[inline(always)]
unsafe fn write_spans(
    starts: *const u16,
    mask: usize,
    base: u32,
    spans: *mut MaybeUninit<Span>,
    cpu: impl CpuSimd,
) {
    // SAFETY: the caller guarantees it.
    unsafe {
        let starts = Vec128::load_unaligned(starts.cast::<u8>(), cpu);
        let kept = Vec256::shuffle_v128(starts, KEPT_SPANS[mask].read(cpu));
        kept.add_u32(base).store_unaligned(spans.cast::<u8>());
    }
}

/// How many bits of a 4-bit mask are set.
#[cpu_multiversion]
#[inline(always)]
fn count4(mask: usize, cpu: impl Cpu) -> usize {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(_) => mask.count_ones() as usize,
        // The counts of all 16 masks, 4 bits each. See count_tokens for why.
        _ => ((0x4332_3221_3221_2110u64 >> (4 * mask)) & 0xf) as usize,
    }
}
