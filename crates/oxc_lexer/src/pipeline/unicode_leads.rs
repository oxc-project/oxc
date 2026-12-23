use oxc_span::Span;
use oxc_syntax::identifier::{is_identifier_part, is_identifier_start};

use crate::{
    error::{DiagCode, DiagSeverity, Diagnostic},
    token::TokenKind,
};

use crate::pipeline::{bytes::decode_char_at, lanes::Lanes};

/// Report non-ASCII chars in code which aren't valid identifier chars.
///
/// [`misc_pre`] records the non-ASCII chars which aren't whitespace, a block at a time,
/// in [LexState::unicode_leads], before it's known which token each is in.
/// This runs once the tokens are known. It skips chars outside code-level tokens
/// (see [`candidate_is_code_level`]) and invalid UTF-8.
///
/// Each remaining char must pass [`is_identifier_start`] if it starts the token's name
/// (after `#` in a private name), or [`is_identifier_part`] if not.
/// A char which fails gets an [`UnexpectedCharacter`] diagnostic,
/// or [`InvalidUtf8`] if it's U+FFFD, because `oxc_parser` treats that as a binary file.
///
/// The chars are in ascending order, so one forward pass over the tokens
/// finds each char's token. Empties leads, keeping its allocation.
///
/// [`misc_pre`]: crate::pipeline::misc::misc_pre
/// [LexState::unicode_leads]: crate::pipeline::lex::LexState::unicode_leads
/// [`UnexpectedCharacter`]: DiagCode::UnexpectedCharacter
/// [`InvalidUtf8`]: DiagCode::InvalidUtf8
pub(super) fn resolve_unicode_leads(
    leads: &mut Vec<(u32, u64)>,
    lanes: &mut Lanes,
    src: &[u8],
    kinds_all: &[TokenKind],
    spans_all: &[Span],
) {
    let k = kinds_all.len();
    let mut ti = 0usize;
    'blocks: for &(block, bits) in leads.iter() {
        let mut bits = bits;
        while bits != 0 {
            let off = block * 64 + bits.trailing_zeros();
            bits &= bits - 1;
            // Leads can be many tokens apart, so gallop then binary search past the current token
            if ti + 1 < k && spans_all[ti].end <= off {
                let rest = &spans_all[ti + 1..k - 1];
                let (mut lo, mut step) = (0, 1);
                while lo + step <= rest.len() && rest[lo + step - 1].end <= off {
                    lo += step;
                    step *= 2;
                }
                let hi = rest.len().min(lo + step);
                ti += 1 + lo + rest[lo..hi].partition_point(|span| span.end <= off);
            }
            let Span { start, end, .. } = spans_all[ti];
            // Skip the leads in the trivia before this token, or in it if it isn't code.
            let code_start = if off < start {
                start
            } else if off >= end {
                break 'blocks; // in the trivia after the last token
            } else if !candidate_is_code_level(kinds_all[ti]) {
                end
            } else {
                off
            };
            if code_start != off {
                bits &= (!0u64).checked_shl(code_start - block * 64).unwrap_or(0);
                continue;
            }
            let Some(ch) = decode_char_at(src, off as usize) else { continue };
            let name_start = spans_all[ti].start
                + u32::from(matches!(
                    kinds_all[ti],
                    TokenKind::PrivateIdent | TokenKind::PrivateIdentEscaped
                ));
            let ok =
                if off == name_start { is_identifier_start(ch) } else { is_identifier_part(ch) };
            if ok {
                continue;
            }
            let code = if ch == '\u{FFFD}' {
                // oxc_parser treats a code-level replacement char as a binary file.
                DiagCode::InvalidUtf8
            } else {
                DiagCode::UnexpectedCharacter
            };
            #[expect(clippy::cast_possible_truncation, reason = "char lengths are 1..=4")]
            let len = ch.len_utf8() as u32;
            lanes.diags.push(Diagnostic { off, len, code, severity: DiagSeverity::Error });
        }
    }
    leads.clear();
}

/// Literal interiors, trivia, and JSX text may legally contain any char.
/// Only candidates landing in code-level tokens are worth checking.
fn candidate_is_code_level(kind: TokenKind) -> bool {
    !(kind.is_trivia()
        || kind.is_string()
        || kind == TokenKind::RegExp
        || (TokenKind::TemplateNoSub..=TokenKind::TemplateTail).contains(&kind)
        || (TokenKind::TemplateNoSubCooked..=TokenKind::TemplateTailCooked).contains(&kind)
        || kind == TokenKind::JsxText)
}
