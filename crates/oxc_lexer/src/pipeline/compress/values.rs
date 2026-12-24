use oxc_simd::{Cpu, DynCpu, cpu_multiversion, cpu_version};
use oxc_span::Span;

use crate::{error::DiagCode, token::tk};

use crate::pipeline::{
    find::{ByteSet, hits64},
    lanes::Lanes,
    masks::{Batch, LIST_MASKS},
};

/// The kinds of the tokens that have a value in the lanes.
const VALUE_KINDS: ByteSet<4> =
    ByteSet::new([tk!(Number), tk!(BigInt), tk!(IdentEscaped), tk!(PrivateIdentEscaped)]);

/// Push the values of the number and escaped identifier tokens, and flag the invalid ones.
#[cpu_multiversion]
#[inline(never)]
pub fn lanes_post(
    src: &[u8],
    kinds: &[u8],
    spans: &[Span],
    src_len: u32,
    lanes: &mut Lanes,
    batch: &mut Batch,
    cpu: impl Cpu,
) {
    let spans = &spans[..kinds.len()];
    let (groups, rest) = kinds.as_chunks::<64>();
    // The last kinds, padded with Eof, which is neither a value nor invalid.
    let mut last = [tk!(Eof); 64];
    last[..rest.len()].copy_from_slice(rest);
    let group_count = kinds.len().div_ceil(64);
    let Batch { masks: [masks, ..], lists: [found, _] } = batch;
    // `tk!(Invalid)` is the byte-class default for stray/control bytes and
    // reaches the output as a 1-byte token. Track "any seen" alongside the
    // value sweep; localize cold.
    let mut any_invalid = false;
    for first in (0..group_count).step_by(LIST_MASKS) {
        let count = (group_count - first).min(LIST_MASKS);
        for (i, mask) in masks[..count].iter_mut().enumerate() {
            let group = groups.get(first + i).unwrap_or(&last);
            *mask = hits64(group, &VALUE_KINDS, [tk!(Invalid)], cpu);
        }
        found.fill(&masks[..count], first, cpu);
        let mut positions = found.positions();
        if let DynCpu::Avx2(cpu) = DynCpu::from(cpu) {
            while let Some(four) = positions.next_four() {
                if four.map(|i| kinds[i]) == [tk!(Number); 4] {
                    lanes.push_four_numbers(src, four.map(|i| spans[i]), cpu);
                } else {
                    for i in four {
                        any_invalid |= !emit_value(src, kinds[i], spans[i], lanes, cpu);
                    }
                }
            }
        }
        for i in positions {
            any_invalid |= !emit_value(src, kinds[i], spans[i], lanes, cpu);
        }
    }
    if any_invalid {
        invalid_diags(src, kinds, spans, src_len, lanes);
    }
}

/// Push the value of a token if its kind is one of [`VALUE_KINDS`]. Returns false for `Invalid`.
#[cpu_multiversion]
#[inline(always)]
fn emit_value(src: &[u8], kind: u8, span: Span, lanes: &mut Lanes, cpu: impl Cpu) -> bool {
    let (s, e) = (span.start as usize, span.end as usize);
    if kind == tk!(Number) {
        lanes.push_number(src, s, e, cpu);
    } else if kind == tk!(BigInt) {
        lanes.push_bigint(src, s, e);
    } else if kind == tk!(IdentEscaped) {
        lanes.push_atom(src, s, e);
    } else if kind == tk!(PrivateIdentEscaped) {
        lanes.push_atom(src, s + 1, e);
    } else {
        return false;
    }
    true
}

/// Push a diagnostic for each `Invalid` token.
///
/// As it's cold code, it's compiled only once, not separately for each CPU feature set,
/// which keeps the binary smaller. `#[inline(never)]` stops it being inlined into
/// the separate copies of its callers.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
fn invalid_diags(src: &[u8], kinds: &[u8], spans: &[Span], src_len: u32, lanes: &mut Lanes) {
    let char_after = |cs: u32| -> u32 {
        if cs >= src_len {
            return 0;
        }
        let b = src[cs as usize];
        let l: u32 = if b < 0x80 {
            1
        } else if b >= 0xF0 {
            4
        } else if b >= 0xE0 {
            3
        } else if b >= 0xC0 {
            2
        } else {
            1
        };
        l.min(src_len - cs)
    };
    for (&k, sp) in kinds.iter().zip(spans) {
        if k == tk!(Invalid) {
            let (s, e) = (sp.start, sp.end);
            let b0 = src[s as usize];
            if b0 == b'\\' {
                lanes.push_diag(s + 1, char_after(s + 1), DiagCode::InvalidIdentifierEscape);
            } else if b0 == b'#' {
                lanes.push_diag(s + 1, char_after(s + 1), DiagCode::UnexpectedCharacter);
            } else {
                lanes.push_diag(s, e - s, DiagCode::UnexpectedCharacter);
            }
        }
    }
}
