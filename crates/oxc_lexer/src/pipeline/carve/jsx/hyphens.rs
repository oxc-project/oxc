use oxc_simd::{Avx2, BASELINE, Cpu, DynCpu, Simd128, Vec256, cpu_multiversion, cpu_version};

use crate::pipeline::{bitmap::Bitmaps, source::Source};

/// JSXIdentifier admits `-`, so `data-x` and `aria-label` are one name token
/// where JS would read three. Fuse every hyphen in `[a, b)` into the run
/// before it: drop its token start and its op_char bit (so coalesce cannot
/// read it as an operator), plus the token start of the run that follows.
///
/// The caller only ever passes name/attribute regions: strings and `{}`
/// containers are consumed whole before the next region begins, so a hyphen
/// reached here is never a minus.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn jsx_glue_hyphens(src: Source, bitmaps: &Bitmaps, a: usize, b: usize, cpu: impl Cpu) {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => jsx_glue_hyphens_avx2(src, bitmaps, a, b, cpu),
        DynCpu::Simd128(cpu) => jsx_glue_hyphens_simd128(src, bitmaps, a, b, cpu),
        _ => jsx_glue_hyphens_generic(src, bitmaps, a, b),
    }
}

/// [`jsx_glue_hyphens`] for AVX2.
#[cpu_version(Avx2)]
#[inline(always)]
fn jsx_glue_hyphens_avx2(src: Source, bitmaps: &Bitmaps, a: usize, b: usize, cpu: Avx2) {
    let n = src.len();
    let mut i = a;
    let mut last = usize::MAX;
    while i < b {
        let chunk = src.padded()[i..].first_chunk::<32>().unwrap();
        let mut m = Vec256::read_unaligned(chunk, cpu).eq_u8(b'-').movemask();
        let rem = b - i;
        if rem < 32 {
            m &= (1u32 << rem) - 1;
        }
        while m != 0 {
            let h = i + m.trailing_zeros() as usize;
            m &= m - 1;
            glue_hyphen_at(n, bitmaps, h, &mut last, cpu);
        }
        i += 32;
    }
}

/// [`jsx_glue_hyphens`] for SIMD128.
#[cpu_version(Simd128)]
#[inline(always)]
fn jsx_glue_hyphens_simd128(src: Source, bitmaps: &Bitmaps, a: usize, b: usize, cpu: Simd128) {
    let n = src.len();
    let mut i = a;
    let mut last = usize::MAX;
    while i < b {
        let chunk = src.padded()[i..].first_chunk::<32>().unwrap();
        let mut m = Vec256::read_unaligned(chunk, cpu).eq_u8(b'-').movemask();
        let rem = b - i;
        if rem < 32 {
            m &= (1u32 << rem) - 1;
        }
        while m != 0 {
            let h = i + m.trailing_zeros() as usize;
            m &= m - 1;
            glue_hyphen_at(n, bitmaps, h, &mut last, cpu);
        }
        i += 32;
    }
}

/// [`jsx_glue_hyphens`] for all other CPUs.
#[cpu_version(Generic)]
#[inline(always)]
fn jsx_glue_hyphens_generic(src: Source, bitmaps: &Bitmaps, a: usize, b: usize) {
    let cpu = BASELINE;

    let n = src.len();
    let mut last = usize::MAX;
    let mut h = a;
    while h < b {
        if src[h] == b'-' {
            glue_hyphen_at(n, bitmaps, h, &mut last, cpu);
        }
        h += 1;
    }
}

#[cpu_multiversion]
#[inline(always)]
fn glue_hyphen_at(n: usize, bitmaps: &Bitmaps, h: usize, last: &mut usize, cpu: impl Cpu) {
    let Bitmaps { token_start, word, op_char, .. } = *bitmaps;
    if h == 0 || !(word.get(h - 1, cpu) || *last == h - 1) {
        return;
    }
    token_start.clear(h, cpu);
    op_char.clear(h, cpu);
    if h + 1 < n && word.get(h + 1, cpu) {
        token_start.clear(h + 1, cpu);
    }
    *last = h;
}
