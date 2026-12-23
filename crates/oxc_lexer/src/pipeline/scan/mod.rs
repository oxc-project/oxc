use oxc_simd::{Cpu, DynCpu, cpu_multiversion};

mod avx2;
mod common;
mod generic;
mod neon;
mod simd128;

#[cfg(test)]
mod tests;

pub(super) use common::{
    LICENSE_MARKS, STRING_BYTES, TemplateEnd, scan_ident_esc, scan_number, scan_quoted, scan_regex,
    scan_tmpl_text,
};

use avx2::{scan_block_comment_avx2, scan_line_comment_avx2};
use generic::{scan_block_comment_generic, scan_line_comment_generic};
use neon::{scan_block_comment_neon, scan_line_comment_neon};
use simd128::{scan_block_comment_simd128, scan_line_comment_simd128};

use crate::pipeline::source::Source;

/// Returns the closing slash or src.len(), and whether there may be a license.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn scan_block_comment(src: Source, i: usize, cpu: impl Cpu) -> (usize, bool) {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => scan_block_comment_avx2(src, i, cpu),
        DynCpu::Neon(cpu) => scan_block_comment_neon(src, i, cpu),
        DynCpu::Simd128(cpu) => scan_block_comment_simd128(src, i, cpu),
        DynCpu::Generic(_) => scan_block_comment_generic(src, i),
    }
}

/// Returns the LineTerminator or src.len(), and whether there may be a license.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn scan_line_comment(src: Source, i: usize, cpu: impl Cpu) -> (usize, bool) {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => scan_line_comment_avx2(src, i, cpu),
        DynCpu::Neon(cpu) => scan_line_comment_neon(src, i, cpu),
        DynCpu::Simd128(cpu) => scan_line_comment_simd128(src, i, cpu),
        DynCpu::Generic(_) => scan_line_comment_generic(src, i),
    }
}
