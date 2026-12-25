use std::iter;

use oxc_simd::{DynCpu, test_cpus};

use crate::{
    PAD,
    options::LexOptions,
    pipeline::{
        bitmap::{Bitmap, Bitmaps, SPARE_BLOCKS},
        source::Source,
    },
};

use super::{classify, generic::classify_generic};

/// The bitmaps and kinds of one classify call, with the spare blocks past the source.
#[derive(Debug, PartialEq, Eq)]
struct Output {
    bitmaps: [Vec<u64>; 7],
    kinds: Vec<[u8; 64]>,
}

impl Output {
    fn new(blocks: usize) -> Self {
        Self { bitmaps: std::array::from_fn(|_| vec![0; blocks]), kinds: vec![[0; 64]; blocks] }
    }

    fn bitmaps_and_kinds(&mut self) -> (Bitmaps<'_>, &mut [[u8; 64]]) {
        let [token_start, word, keyword_initial, op_char, digit_dot, misc, opener] =
            self.bitmaps.each_mut().map(|bitmap| Bitmap::new(bitmap));
        let bitmaps =
            Bitmaps { token_start, word, keyword_initial, op_char, digit_dot, misc, opener };
        (bitmaps, &mut self.kinds)
    }
}

#[test_cpus]
fn classify_matches_generic(cpu: DynCpu) {
    let mut s = 0x9e37_79b9_7f4a_7c15u64;
    for case in 0..2000u32 {
        let n = 1 + (xorshift(&mut s) % 300) as usize;
        // Every byte value, so control chars and non-ASCII bytes are covered as well as ASCII
        let mut src: Vec<u8> = iter::repeat_with(|| xorshift(&mut s) as u8).take(n).collect();
        if case.is_multiple_of(2) {
            for b in &mut src {
                *b &= 0x7F;
            }
        }
        src.resize(n + PAD, 0);
        let source = Source::new(&src, n);
        let blocks = source.block_count() + SPARE_BLOCKS;
        for (ts, jsx) in [(false, false), (false, true), (true, false), (true, true)] {
            let options = LexOptions { ts, jsx, ..LexOptions::default() };
            let (mut simd, mut generic) = (Output::new(blocks), Output::new(blocks));
            let (bitmaps, kinds) = simd.bitmaps_and_kinds();
            classify(source, &options, &bitmaps, kinds, cpu);
            let (padded, _) = source.padded().as_chunks::<64>();
            let (bitmaps, kinds) = generic.bitmaps_and_kinds();
            classify_generic(&options, padded, n, &bitmaps, kinds);
            // The kinds of the padding are never read.
            for output in [&mut simd, &mut generic] {
                output.kinds.as_flattened_mut()[n..].fill(0);
            }
            assert_eq!(simd, generic, "case {case}, ts {ts}, jsx {jsx}");
        }
    }
}

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}
