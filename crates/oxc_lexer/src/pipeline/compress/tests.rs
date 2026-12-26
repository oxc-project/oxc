use std::{iter, mem::MaybeUninit};

use oxc_span::Span;

use oxc_simd::{DynCpu, test_cpus};

use crate::pipeline::{
    bitmap::{Bitmap, SPARE_BLOCKS},
    kinds::Kinds,
};

use crate::token::{TRIVIA_MAX, TRIVIA_MIN, TokenKind, tk};

use super::{Stage, write_tokens};

#[test_cpus]
fn write_tokens_matches_scalar_reference(cpu: DynCpu) {
    let mut cases: Vec<Vec<u64>> = Vec::new();
    let all_pairs: Vec<u64> = (0..65536u64)
        .collect::<Vec<_>>()
        .chunks(4)
        .map(|c| c.iter().enumerate().fold(0u64, |w, (i, v)| w | (v << (16 * i))))
        .collect();
    cases.push(all_pairs);
    let mut s = 0x9e37_79b9_7f4a_7c15u64;
    for _ in 0..3 {
        cases.push(iter::repeat_with(|| xorshift(&mut s)).take(512).collect());
    }
    cases.push(
        iter::repeat_with(|| xorshift(&mut s) & xorshift(&mut s) & xorshift(&mut s))
            .take(512)
            .collect(),
    );
    cases.push(
        iter::repeat_with(|| xorshift(&mut s) | xorshift(&mut s) | xorshift(&mut s))
            .take(512)
            .collect(),
    );
    cases.push(vec![!0u64; 64]);
    cases.push({
        let mut v = vec![0u64; 64];
        v[63] = 1u64 << 63;
        v
    });
    // Few tokens, so that whole runs of blocks have none
    cases.push(
        iter::repeat_with(|| u64::from(xorshift(&mut s).is_multiple_of(40))).take(512).collect(),
    );
    // Any number of blocks, and of tokens in the last one
    for blocks in 0..70 {
        cases
            .push(iter::repeat_with(|| xorshift(&mut s) & xorshift(&mut s)).take(blocks).collect());
    }

    let declared = TokenKind::VARIANTS;
    let mut stage = Stage::new();
    for (case, st) in cases.iter_mut().enumerate() {
        // From no trivia to all trivia, so the groups of 8 see a wide range of keep masks
        for trivia_per_8 in if case == 0 { 2..=2 } else { 0..=8u64 } {
            // The source ends within the last block, after which there are no tokens
            let n = (st.len() * 64).saturating_sub(trivia_per_8 as usize * 7);
            if let Some(last) = st.last_mut() {
                *last &= !0u64 >> (trivia_per_8 * 7);
            }
            let mut kind: Vec<u8> = iter::repeat_with(|| {
                if xorshift(&mut s) % 8 < trivia_per_8 {
                    TRIVIA_MIN + (xorshift(&mut s) % u64::from(TRIVIA_MAX - TRIVIA_MIN + 1)) as u8
                } else {
                    declared[xorshift(&mut s) as usize % declared.len()] as u8
                }
            })
            .take(st.len() * 64)
            .collect();

            let starts: Vec<usize> =
                (0..n).filter(|&pos| (st[pos / 64] >> (pos % 64)) & 1 != 0).collect();
            let ends = starts.iter().copied().skip(1).chain([n]);
            let kept: Vec<(Span, u8)> = iter::zip(starts.iter().copied(), ends)
                .map(|(start, end)| (Span::new(start as u32, end as u32), kind[start]))
                .filter(|(_, k)| !(TRIVIA_MIN..=TRIVIA_MAX).contains(k) || *k == tk!(Hashbang))
                .collect();

            let marker = Span::new(u32::MAX, u32::MAX);
            let mut spans = vec![MaybeUninit::new(marker); n + 16];
            let mut sig_kinds = vec![MaybeUninit::new(0xFFu8); n + 16];
            // SAFETY: every byte of kind is a declared kind.
            let kinds = unsafe { Kinds::new(&mut kind) };
            let mut st = [st.as_slice(), &[0; SPARE_BLOCKS]].concat();
            let (starts, stage) = (Bitmap::new(&mut st), &mut stage);
            let w = write_tokens(n, starts, kinds, stage, &mut spans, &mut sig_kinds, cpu);
            assert!(init(&spans[n + 8..]).iter().all(|&s| s == marker), "spans past n (n={n})");
            assert!(init(&sig_kinds[n + 8..]).iter().all(|&k| k == 0xFF), "kinds past n (n={n})");
            let written: Vec<(Span, u8)> =
                iter::zip(init(&spans[..w]), init(&sig_kinds[..w])).collect();
            assert_eq!(written, kept, "n={n}, trivia_per_8={trivia_per_8}");
        }
    }
}

/// The values of slots that the test filled before the kernel wrote any.
fn init<T: Copy>(slots: &[MaybeUninit<T>]) -> Vec<T> {
    // SAFETY: the test makes every slot initialized.
    slots.iter().map(|slot| unsafe { slot.assume_init() }).collect()
}

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}
