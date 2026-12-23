use oxc_simd::{Cpu, cpu_multiversion};

use crate::pipeline::{
    bitmap::{Bitmaps, bits_from},
    find::{ByteSet, find_set, hits64},
    kinds::Kinds,
    source::Source,
};

use super::{super::openers::Openers, mark_stray_quotes};

/// What ends a run of JSX text.
const TEXT_BYTES: ByteSet<4> = ByteSet::new([b'<', b'>', b'{', b'}']);

/// Blocks whose stops [`Stops`] works out at once. Few, as clearing them costs short sources.
const CHUNK: usize = 32;

/// JavaScript in a container or a substitution, which stops at openers and braces.
pub(super) const BRACED: usize = 0;

/// A tag, which stops at openers, braces and angle brackets. [`tag_stop_at`] skips needless ones.
pub(super) const TAG: usize = 1;

/// Text, which stops at braces and angle brackets.
pub(super) const TEXT: usize = 2;

/// The bytes that mean something in a tag.
const TAG_BYTES: ByteSet<6> = ByteSet::new([b'"', b'\'', b'/', b'<', b'>', b'{']);

/// First stop of a tag at or after s. Only a malformed tag has a stray backtick or brace.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn tag_stop_at(src: Source, kinds: Kinds, s: usize, cpu: impl Cpu) -> usize {
    if s < src.len() && matches!(src[s], b'`' | b'}') {
        return find_tag_stop(src, kinds, s, cpu);
    }
    s
}

#[cpu_multiversion]
#[cold]
#[inline(never)]
fn find_tag_stop(src: Source, kinds: Kinds, s: usize, cpu: impl Cpu) -> usize {
    let stop = find_set(src, s, &TAG_BYTES, [], cpu);
    mark_stray_quotes(src, kinds, s, stop);
    stop
}

/// Finds the next stop of each JSX carve mode, nearly always within 64 bytes.
pub(super) struct Stops<'a> {
    src: Source<'a>,
    bitmaps: Bitmaps<'a>,
    openers: Openers<'a>,
    /// For each mode, a bit per stop in the blocks of the current chunk and the first of the next.
    stops: [[u64; CHUNK + 1]; 3],
    /// Which run of [`CHUNK`] blocks is current.
    chunk: usize,
}

impl<'a> Stops<'a> {
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn new(src: Source<'a>, bitmaps: &Bitmaps<'a>, cpu: impl Cpu) -> Self {
        Self {
            src,
            bitmaps: *bitmaps,
            openers: Openers::new(bitmaps.opener, 0, cpu),
            stops: [[0; CHUNK + 1]; 3],
            chunk: usize::MAX,
        }
    }

    /// First opener at or after i, or a position past the source if there is none.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn opener(&mut self, i: usize, cpu: impl Cpu) -> usize {
        self.openers.seek(i, cpu);
        self.openers.take(cpu)
    }

    /// First stop of MODE at or after i, or a position past the source if there is none.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn next<const MODE: usize>(&mut self, i: usize, cpu: impl Cpu) -> usize {
        let block = i / 64;
        if block / CHUNK != self.chunk {
            self.fill(block / CHUNK, cpu);
        }
        let stops = &self.stops[MODE];
        let bits = bits_from(i, stops[block % CHUNK], stops[block % CHUNK + 1]);
        if bits == 0 {
            return self.later::<MODE>(block + 1, cpu);
        }
        i + bits.trailing_zeros() as usize
    }

    /// First stop of MODE in this block or a later one.
    #[cpu_multiversion]
    #[inline(never)]
    fn later<const MODE: usize>(&mut self, mut block: usize, cpu: impl Cpu) -> usize {
        while block < self.src.block_count() {
            if block / CHUNK != self.chunk {
                self.fill(block / CHUNK, cpu);
            }
            for bits in &self.stops[MODE][block % CHUNK..CHUNK] {
                if *bits != 0 {
                    return block * 64 + bits.trailing_zeros() as usize;
                }
                block += 1;
            }
        }
        usize::MAX
    }

    /// Work out a chunk's stops. Carving only clears `op_char` behind the cursor, out of reach.
    #[cpu_multiversion]
    #[inline(never)]
    fn fill(&mut self, chunk: usize, cpu: impl Cpu) {
        let is_clear = self.chunk == usize::MAX;
        self.chunk = chunk;
        let first = chunk * CHUNK;
        let count = self.src.block_count().saturating_sub(first).min(CHUNK + 1);
        if count <= CHUNK && !is_clear {
            // The last chunk of the source, over an earlier one.
            for stops in &mut self.stops {
                stops[count..].fill(0);
            }
        }
        let (blocks, _) = self.src.padded().as_chunks::<64>();
        let blocks = &blocks[first..first + count];
        let opener = self.bitmaps.opener.blocks(first, count);
        let op_char = self.bitmaps.op_char.blocks(first, count);
        let [braced, tag, text] = &mut self.stops;
        let (braced, tag, text) = (&mut braced[..count], &mut tag[..count], &mut text[..count]);
        for i in 0..count {
            text[i] = hits64(&blocks[i], &TEXT_BYTES, [], cpu);
        }
        // A loop of its own, which LLVM makes vector code of.
        for i in 0..count {
            // Of these, only the angle brackets are operator characters.
            braced[i] = opener[i].get() | (text[i] & !op_char[i].get());
            tag[i] = opener[i].get() | text[i];
        }
    }
}
