use oxc_simd::{Cpu, CpuSimd, DynCpu, cpu_multiversion};

use crate::token::TokenKind;

use crate::pipeline::{
    bitmap::Bitmap,
    keywords::{KeywordKinds, keyword_kinds, kw_match, kw_match_at, kw_match_simd},
    kinds::Kinds,
    masks::{LIST_MASKS, MaskList},
    source::Source,
};

/// How many blocks coalesce handles together.
pub const KWB: usize = LIST_MASKS;

/// Set the kinds of the candidates that are keywords. Those of the others stay `Ident`.
///
/// This must come before the numbers of the batch: one that starts with a dot right after a word
/// (`case.5`) has the kind of a word char.
///
/// # SAFETY
///
/// The candidates must be positions in the source, and `kinds` must have 16 more than the source.
#[cpu_multiversion]
#[inline(always)]
pub(super) unsafe fn kw_flush(
    is_ts: bool,
    src: Source,
    word: Bitmap,
    kinds: Kinds,
    candidates: &MaskList,
    cpu: impl Cpu,
) {
    let table = keyword_kinds(is_ts);
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => kw_flush_simd(src, kinds, candidates, table, cpu),
        DynCpu::Neon(cpu) => kw_flush_simd(src, kinds, candidates, table, cpu),
        DynCpu::Simd128(cpu) => kw_flush_simd(src, kinds, candidates, table, cpu),
        DynCpu::Generic(cpu) => {
            for p in candidates.positions() {
                let len = word.get64(p, cpu).trailing_ones() as usize;
                kinds.set(p, kw_match(src.window(p), len, table, cpu));
            }
        }
    }
}

/// [`kw_flush`] for the vectors, which finds the end of a word in the kinds that classify gave it.
#[cpu_multiversion]
#[inline(never)]
unsafe fn kw_flush_simd(
    src: Source,
    kinds: Kinds,
    candidates: &MaskList,
    table: &KeywordKinds,
    cpu: impl CpuSimd,
) {
    for p in candidates.positions() {
        let text = &*src.as_ptr().add(p).cast::<[u8; 16]>();
        let text_kinds = kinds.as_ptr().add(p);
        let kind = kw_match_simd(text, &*text_kinds.cast::<[u8; 16]>(), table, cpu);
        text_kinds.write(kind as u8);
    }
}

/// Check if the word starting at `pos` is a keyword, outside of a batch.
///
/// For `glue_number`, which makes a token start of a word directly after a number (`3in`).
/// The word isn't in a batch if it's in a JSX tag, where carving clears the keyword initials.
///
/// Returns the keyword's kind, or Ident if it is not a keyword.
#[cpu_multiversion]
#[inline]
pub(super) fn kw_match_word(
    is_ts: bool,
    src: Source,
    word: Bitmap,
    pos: usize,
    cpu: impl Cpu,
) -> TokenKind {
    let len = word.next0(pos, src.len(), cpu) - pos;
    kw_match_at(is_ts, src.padded(), pos, len, cpu)
}

#[cfg(test)]
mod tests {
    use oxc_simd::test_cpus;

    use crate::{PAD, token::tk};

    use super::*;

    /// Check [`kw_flush`] finds where each word ends and sets its kind,
    /// including for words longer than 16 bytes, and words crossing a 64-byte boundary.
    #[test_cpus]
    fn test_kw_flush(cpu: impl Cpu) {
        let words: [(usize, &str, TokenKind, bool); 6] = [
            (3, "class", TokenKind::KwClass, false),
            (20, "interface", TokenKind::KwInterface, true),
            (40, "instanceof", TokenKind::KwInstanceof, false),
            (58, "instanceofabcdefghijklmnopqrstuvwxyz", TokenKind::Ident, false),
            (100, "abcdefghijklmnopq", TokenKind::Ident, false),
            (125, "typeof", TokenKind::KwTypeof, false),
        ];

        let mut src = [b' '; 256];
        let mut kinds = [tk!(Whitespace); 256];
        let mut word_bitmap = [0u64; 5];
        let mut candidates = [0u64; 4];
        for &(pos, text, _, _) in &words {
            src[pos..pos + text.len()].copy_from_slice(text.as_bytes());
            for i in pos..pos + text.len() {
                kinds[i] = tk!(Ident);
                word_bitmap[i >> 6] |= 1 << (i & 63);
            }
            candidates[pos >> 6] |= 1 << (pos & 63);
        }
        let mut list = MaskList::new();
        list.fill(&candidates, 0, cpu);

        for is_ts in [false, true] {
            let mut kinds = kinds; // Clone
            // SAFETY: `src` and `kinds` cover every word plus 16 bytes,
            // and `word_bitmap` has a spare `u64` after the last word
            unsafe {
                kw_flush(
                    is_ts,
                    Source::new(&src, src.len() - PAD),
                    Bitmap::new(&mut word_bitmap),
                    Kinds::new(&mut kinds),
                    &list,
                    cpu,
                );
            }

            for &(pos, text, mut kind, is_ts_only_keyword) in &words {
                if is_ts_only_keyword && !is_ts {
                    kind = TokenKind::Ident;
                }
                assert_eq!(kinds[pos], kind as u8, "`{text}` (is_ts = {is_ts})");
            }
        }
    }
}
