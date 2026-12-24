use std::mem;

use oxc_simd::{Cpu, cpu_multiversion};

use crate::pipeline::{
    bitmap::Bitmaps,
    find::find_set,
    lanes::Lanes,
    lex::{Lex, LexState},
};

use super::{
    comments::{
        html_close_comment_at, html_open_comment_at, lex_html_close_comment, lex_html_open_comment,
    },
    common::{
        BRACE_OPENER_BYTES, OPENER_BYTES, OPENER_MODULE_BYTES, OPENER8_BYTES, OPENER8_MODULE_BYTES,
        Substitutions, is_unicode_escape_brace, lex_hashbang, lex_slash, lex_string,
        skip_unicode_brace_escape,
    },
    openers::Openers,
};

#[cpu_multiversion]
pub(super) fn carve_js(lex: Lex, state: &mut LexState, lanes: &mut Lanes, cpu: impl Cpu) {
    let Lex { src, bitmaps, kinds, .. } = lex;
    let Bitmaps { token_start, opener, .. } = *bitmaps;
    // Reuse the previous lex's allocation, which matters for small inputs
    let mut subs = mem::take(&mut state.substitutions);
    subs.clear();
    let mut i = lex_hashbang(src, token_start, kinds, cpu);
    if state.html_comments {
        i = carve_find::<true>(lex, i, &mut subs, state, lanes, cpu);
    }
    let mut openers = Openers::new(opener, i, cpu);
    loop {
        let s = openers.take(cpu);
        if s >= src.len() {
            break;
        }
        let c = src[s];
        i = match c {
            b'"' | b'\'' => {
                // The next opener nearly always is the closing quote. Guessing so means the next
                // string needn't wait for this one's length.
                let next = openers.take(cpu);
                let end = lex_string(src, token_start, kinds, s, c, lanes, cpu);
                if end == next.wrapping_add(1) {
                    continue;
                }
                end
            }
            b'/' => lex_slash(lex, s, lanes, &mut state.disambiguate, cpu),
            _ => {
                let end = subs.lex_template(src, token_start, kinds, s, lanes, cpu);
                if subs.is_empty() {
                    end
                } else {
                    carve_find::<false>(lex, end, &mut subs, state, lanes, cpu)
                }
            }
        };
        openers.seek(i, cpu);
    }
    state.substitutions = subs;
}

/// Carve from i, also looking for HTML-like comments, or for braces until substitutions close.
#[cpu_multiversion]
#[inline(never)]
fn carve_find<const HTML: bool>(
    lex: Lex,
    mut i: usize,
    subs: &mut Substitutions,
    state: &mut LexState,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) -> usize {
    let Lex { src, bitmaps, kinds, options } = lex;
    let Bitmaps { token_start, op_char, .. } = *bitmaps;
    let LexState { disambiguate, .. } = state;
    let module = options.source_type_module;
    while HTML || !subs.is_empty() {
        // HTML close comments only exist in scripts, so modules needn't stop at closing brackets
        let s = match (subs.is_empty(), module) {
            _ if !HTML => find_set(src, i, &BRACE_OPENER_BYTES, [], cpu),
            (true, false) => find_set(src, i, &OPENER_BYTES, [], cpu),
            (true, true) => find_set(src, i, &OPENER_MODULE_BYTES, [], cpu),
            (false, false) => find_set(src, i, &OPENER8_BYTES, [], cpu),
            (false, true) => find_set(src, i, &OPENER8_MODULE_BYTES, [], cpu),
        };
        if s >= src.len() {
            return src.len();
        }
        let c = src[s];
        match c {
            b'"' | b'\'' => {
                i = lex_string(src, token_start, kinds, s, c, lanes, cpu);
            }
            b'`' => {
                i = subs.lex_template(src, token_start, kinds, s, lanes, cpu);
            }
            b'{' => {
                if is_unicode_escape_brace(src, s, cpu) {
                    i = skip_unicode_brace_escape(src, s, cpu);
                } else {
                    subs.open_brace();
                    i = s + 1;
                }
            }
            b'}' => {
                i = subs.close_brace(src, token_start, kinds, s, lanes, cpu);
            }
            b'/' => {
                i = lex_slash(lex, s, lanes, disambiguate, cpu);
            }
            b'<' => {
                // Annex B B.1.1: `<!--` begins a line comment.
                i = if html_open_comment_at(src, s, module, cpu) {
                    lex_html_open_comment(src, token_start, kinds, op_char, s, module, lanes)
                } else {
                    s + 1
                };
            }
            b'>' => {
                // Annex B B.1.3: `-->` begins a line comment, but only at line start.
                i = if html_close_comment_at(src, s, module, cpu) {
                    lex_html_close_comment(src, token_start, kinds, op_char, s, lanes)
                } else {
                    s + 1
                };
            }
            _ => {
                i = s + 1;
            }
        }
    }
    i
}
