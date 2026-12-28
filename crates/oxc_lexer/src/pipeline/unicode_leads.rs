use oxc_simd::{Cpu, cpu_multiversion};
use oxc_syntax::identifier::{is_identifier_part, is_identifier_start};

use crate::{
    error::{DiagCode, DiagSeverity, Diagnostic},
    token::{is_trivia_byte, matches_tk},
};

use crate::pipeline::{bytes::decode_char_at, lanes::Lanes, lex::Lex};

/// Report non-ASCII chars in code which aren't valid identifier chars.
///
/// [`misc_pre`] records the non-ASCII chars which aren't whitespace, a block at a time,
/// in [LexState::unicode_leads], before it's known which token each is in.
/// This runs once the token starts and kinds are final. It skips chars outside code-level tokens
/// (see [`is_code_level`]) and invalid UTF-8.
///
/// Each remaining char must pass [`is_identifier_start`] if it starts the token's name
/// (after `#` in a private name), or [`is_identifier_part`] if not.
/// A char which fails gets an [`UnexpectedCharacter`] diagnostic,
/// or [`InvalidUtf8`] if it's U+FFFD, because `oxc_parser` treats that as a binary file.
///
/// [`misc_pre`]: crate::pipeline::misc::misc_pre
/// [LexState::unicode_leads]: crate::pipeline::lex::LexState::unicode_leads
/// [`UnexpectedCharacter`]: DiagCode::UnexpectedCharacter
/// [`InvalidUtf8`]: DiagCode::InvalidUtf8
#[cpu_multiversion]
#[inline(never)]
pub(super) fn resolve_unicode_leads(
    lex: Lex,
    leads: &[(u32, u64)],
    lanes: &mut Lanes,
    cpu: impl Cpu,
) {
    let Lex { src, bitmaps, kinds, .. } = lex;
    let token_start = bitmaps.token_start;
    // The start of the token at the end of the blocks before `seen`.
    let (mut token, mut seen) = (0, 0);
    for &(block, mut leads) in leads {
        let block = block as usize;
        // A token may be many blocks long, so don't look back past the blocks already seen.
        for before in (seen..block).rev() {
            let starts = token_start.block(before, cpu);
            if starts != 0 {
                token = before * 64 + starts.ilog2() as usize;
                break;
            }
        }
        seen = block;
        let starts = token_start.block(block, cpu);
        while leads != 0 {
            let up_to_lead = leads ^ (leads - 1);
            if starts & up_to_lead != 0 {
                token = block * 64 + (starts & up_to_lead).ilog2() as usize;
            }
            // The leads before the next token.
            let next = starts & !up_to_lead;
            let in_token = leads & !next & next.wrapping_sub(1);
            leads &= !in_token;
            let kind = kinds.get(token);
            if is_code_level(kind, cpu) {
                let is_private = matches_tk!(kind, PrivateIdent | PrivateIdentEscaped);
                let name_start = token + usize::from(is_private);
                check_chars(src.bytes(), block * 64, in_token, name_start, lanes);
            }
        }
    }
}

/// Check the chars at the bits of `leads`, which are for `base` on, in the token whose name starts at `name_start`.
fn check_chars(src: &[u8], base: usize, mut leads: u64, name_start: usize, lanes: &mut Lanes) {
    while leads != 0 {
        let off = base + leads.trailing_zeros() as usize;
        leads &= leads - 1;
        let Some(ch) = decode_char_at(src, off) else { continue };
        let ok = if off == name_start { is_identifier_start(ch) } else { is_identifier_part(ch) };
        if ok {
            continue;
        }
        let code = if ch == '\u{FFFD}' {
            // oxc_parser treats a code-level replacement char as a binary file.
            DiagCode::InvalidUtf8
        } else {
            DiagCode::UnexpectedCharacter
        };
        let (off, len) = (off as u32, ch.len_utf8() as u32);
        lanes.diags.push(Diagnostic { off, len, code, severity: DiagSeverity::Error });
    }
}

/// Literal interiors, trivia, and JSX text may legally contain any char.
/// Only candidates landing in code-level tokens are worth checking.
#[cpu_multiversion]
#[inline(always)]
fn is_code_level(kind: u8, cpu: impl Cpu) -> bool {
    !(is_trivia_byte(kind, cpu)
        || matches_tk!(
            kind,
            String
                | RegExp
                | TemplateNoSub
                | TemplateHead
                | TemplateMiddle
                | TemplateTail
                | JsxText
        ))
}
