use oxc_simd::{BASELINE, cpu_version};

use crate::token::{OP_KIND_BASE, matches_tk, tk};

use crate::pipeline::disambiguate::{
    RULE_SCAN_CAP,
    common::{Peek, Prev, TokensView},
};

/// Where a bounded walk starts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Anchor {
    /// A statement starts at the token here.
    Stmt(usize),
    /// An operand starts at the paren here, whose group holds the query.
    Expr(usize),
}

/// Is the word at `p` an attribute inside a JSX opening tag? Scans back over attribute names,
/// values and `=` to the tag's `<`.
#[cpu_version(Generic)]
fn in_jsx_tag(tokens: &TokensView, p: usize) -> bool {
    let cpu = BASELINE;

    let mut q = tokens.prev_sig(p, cpu);
    let mut steps = 0u32;
    while let Some(w) = q {
        steps += 1;
        if steps > RULE_SCAN_CAP {
            // Out of budget: assume a tag, which only costs an anchor.
            return true;
        }
        let k = tokens.base_kind(w, cpu);
        if k == tk!(JsxLt) {
            return true;
        }
        if k >= OP_KIND_BASE {
            match tokens.src[w] {
                b'=' => {}
                b'}' | b')' | b']' => {
                    let Some(o) = tokens.match_delim_back(w, cpu) else {
                        return false;
                    };
                    q = tokens.prev_sig(o, cpu);
                    continue;
                }
                _ => return false,
            }
        } else if !matches_tk!(k, Ident | String | Number | BigInt | TemplateNoSub) {
            return false;
        }
        q = tokens.prev_sig(w, cpu);
    }
    false
}

/// May the `{` at `q` hold an expression: a JSX child or attribute value (after a tag's `>`, text,
/// an `=`, or another such `{...}`)? A `{` there never opens a block with a named function or class.
#[cpu_version(Generic)]
fn maybe_jsx_container(tokens: &TokensView, mut q: usize) -> bool {
    let cpu = BASELINE;

    for _ in 0..RULE_SCAN_CAP {
        match tokens.prev_token(q, cpu) {
            Prev::Op(w, b'}') => match tokens.match_delim_back(w, cpu) {
                Some(o) => q = o,
                None => return true,
            },
            Prev::Op(w, b'=') => return tokens.src[w + 1] != b'>',
            Prev::Op(_, b'>') => return true,
            Prev::Other(w) => return matches_tk!(tokens.base_kind(w, cpu), JsxText | JsxTagEnd),
            _ => return false,
        }
    }
    true
}

/// Is the `;` at `p` in a for head? Scans back over groups to the paren or brace holding it; past
/// the cap, assumes a head, which only costs an anchor.
#[cpu_version(Generic)]
fn in_for_head(tokens: &TokensView, p: usize) -> bool {
    let cpu = BASELINE;

    let mut q = tokens.prev_sig(p, cpu);
    let mut steps = 0u32;
    // A head's second `;` has the first before it.
    let mut semicolons = 0u32;
    while let Some(w) = q {
        steps += 1;
        if steps > RULE_SCAN_CAP {
            return true;
        }
        if tokens.base_kind(w, cpu) >= OP_KIND_BASE {
            match tokens.src[w] {
                b'(' => return true,
                b'{' => return false,
                b';' => {
                    semicolons += 1;
                    if semicolons > 1 {
                        return false;
                    }
                }
                b'}' | b')' | b']' => {
                    let Some(o) = tokens.match_delim_back(w, cpu) else {
                        return true;
                    };
                    q = tokens.prev_sig(o, cpu);
                    continue;
                }
                _ => {}
            }
        }
        q = tokens.prev_sig(w, cpu);
    }
    false
}

/// Can the token at `f` follow a statement keyword but not a property, member or attribute name?
#[cpu_version(Generic)]
#[rustfmt::skip::macros(matches_tk)]
fn keyword_follower(f: Peek) -> bool {
    if f.kind >= OP_KIND_BASE {
        return matches!(f.byte, b'{' | b'-' | b'+' | b'~' | b'*' | b'@');
    }
    matches_tk!(f.kind,
        Ident | String | Number | BigInt | TemplateNoSub | TemplateHead | RegExp
        | PrivateIdent | JsxLt
    )
}

/// Does a statement start at `p` as far as the token before it can tell? `}` needs the JSX check
/// (an attribute after a `{...}` value); a line break allows a statement after anything else.
#[cpu_version(Generic)]
fn stmt_boundary(tokens: &TokensView, p: usize, prev: Prev) -> bool {
    let cpu = BASELINE;

    match prev {
        Prev::None => true,
        Prev::Op(_, b';' | b'{' | b')' | b':') => true,
        Prev::Op(_, b'}') => !in_jsx_tag(tokens, p),
        // A paren holds no statement: a declaration after it is a for head's, on any line.
        Prev::Op(_, b'(') => false,
        Prev::Word(_, tk!(KwElse | KwDo | KwExport | KwDefault | KwDeclare | KwAbstract)) => true,
        Prev::Op(q, _) | Prev::Word(q, _) | Prev::Other(q) => {
            let e = tokens.next_start(q + 1, cpu);
            tokens.line_break_between(e, p, cpu) && !in_jsx_tag(tokens, p)
        }
    }
}

/// Is the word at `p` an anchor? Also its keyword code (0: a plain name).
#[cpu_version(Generic)]
pub(super) fn anchor_at(tokens: &TokensView, p: usize) -> (u8, Option<Anchor>) {
    let cpu = BASELINE;

    let e = tokens.next_start(p + 1, cpu);
    let kw = tokens.word_kw(p, e - p, cpu);
    (kw, anchor_of(tokens, p, e, kw))
}

#[cpu_version(Generic)]
#[rustfmt::skip::macros(tk)]
fn anchor_of(tokens: &TokensView, p: usize, e: usize, kw: u8) -> Option<Anchor> {
    let cpu = BASELINE;

    if kw == 0 {
        return None;
    }
    let prev = tokens.prev_token(p, cpu);
    // A property name.
    if prev.is_member_dot(tokens) {
        return None;
    }
    let f = tokens.peek(e, cpu);
    if f.kind == tk!(Eof) {
        return None;
    }
    let f_kw = if f.kind == tk!(Ident) { tokens.ident_kw(f.pos, cpu) } else { 0 };
    let same_line = !tokens.line_break_between(e, f.pos, cpu);
    match kw {
        // A named function or class where only a declaration can start.
        tk!(KwFunction | KwClass | KwAsync) => {
            let head = match kw {
                tk!(KwAsync) if f_kw == tk!(KwFunction) => tokens.peek(f.pos + 1, cpu),
                tk!(KwAsync) => return None,
                _ => f,
            };
            // On a later line the name may be the class member after a field named by the keyword.
            let named = (head.kind == tk!(Ident)
                || (kw != tk!(KwClass) && head.kind >= OP_KIND_BASE && head.byte == b'*'))
                && !tokens.line_break_between(p, head.pos, cpu);
            let start = match prev {
                Prev::None => true,
                Prev::Op(q, b'{') => !maybe_jsx_container(tokens, q),
                Prev::Op(q, b';') => !in_for_head(tokens, q),
                Prev::Op(_, b'}') => !in_jsx_tag(tokens, p),
                Prev::Word(_, w) => {
                    matches_tk!(w, KwElse | KwDo | KwExport | KwDefault | KwDeclare | KwAbstract)
                        && !in_jsx_tag(tokens, p)
                }
                _ => false,
            };
            (named && start).then_some(Anchor::Stmt(p))
        }
        // Not `with`: its statement anchors at the paren, and `with {` opens import attributes.
        tk!(
            KwVar | KwConst | KwReturn | KwThrow | KwCase | KwExport | KwImport | KwEnum | KwElse
            | KwDo | KwTry | KwFinally | KwBreak | KwContinue | KwDebugger | KwIf | KwFor | KwWhile
            | KwSwitch | KwCatch
        ) => {
            // On a later line the follower may be the class member after a field named `kw`.
            if same_line && keyword_follower(f) && stmt_boundary(tokens, p, prev) {
                Some(Anchor::Stmt(p))
            } else {
                None
            }
        }
        tk!(KwLet | KwType | KwInterface | KwNamespace | KwModule | KwDeclare | KwAbstract) => {
            if !same_line {
                return None;
            }
            let ok = match kw {
                tk!(KwLet) => {
                    f.kind == tk!(Ident)
                        && f_kw == 0
                        && second_follower(tokens, f.pos, &[b'=', b';', b':', b','])
                }
                tk!(KwType) => {
                    f.kind == tk!(Ident)
                        && f_kw == 0
                        && second_follower(tokens, f.pos, &[b'=', b'<'])
                }
                tk!(KwInterface) => {
                    f.kind == tk!(Ident)
                        && f_kw == 0
                        && (second_follower(tokens, f.pos, &[b'{', b'<'])
                            || second_word(tokens, f.pos) == tk!(KwExtends))
                }
                tk!(KwNamespace) => {
                    f.kind == tk!(Ident)
                        && f_kw == 0
                        && second_follower(tokens, f.pos, &[b'{', b'.'])
                }
                tk!(KwModule) => {
                    ((f.kind == tk!(Ident) && f_kw == 0) || f.kind == tk!(String))
                        && second_follower(tokens, f.pos, &[b'{'])
                }
                tk!(KwDeclare) => matches_tk!(
                    f_kw,
                    KwConst | KwLet | KwVar | KwFunction | KwClass | KwModule | KwNamespace
                    | KwGlobal | KwEnum | KwInterface | KwType | KwAbstract | KwAsync
                ),
                _ => f_kw == tk!(KwClass),
            };
            if !ok {
                return None;
            }
            let boundary = match prev {
                Prev::None => true,
                Prev::Op(_, b';') => true,
                Prev::Op(_, b'{') => kw == tk!(KwLet),
                Prev::Op(_, b'}') => !in_jsx_tag(tokens, p),
                Prev::Word(_, tk!(KwExport | KwDeclare)) => true,
                _ => false,
            };
            if boundary { Some(Anchor::Stmt(p)) } else { None }
        }
        _ => None,
    }
}

/// Is the significant token after the word at `f` one of `ops`?
#[cpu_version(Generic)]
fn second_follower(tokens: &TokensView, f: usize, ops: &[u8]) -> bool {
    let cpu = BASELINE;

    let s = tokens.peek(f + 1, cpu);
    s.kind >= OP_KIND_BASE && ops.contains(&s.byte)
}

/// Keyword code of the significant word after the word at `f` (0 if none).
#[cpu_version(Generic)]
fn second_word(tokens: &TokensView, f: usize) -> u8 {
    let cpu = BASELINE;

    let s = tokens.peek(f + 1, cpu);
    if s.kind == tk!(Ident) { tokens.ident_kw(s.pos, cpu) } else { 0 }
}

/// The `(` at `p` holds the query: where the walk starts when the token before makes the paren an
/// expression's (a call, a grouping, a statement head). None when it may be a type's, such as after
/// `:`, `=`, `,`, `<` or `=>`: the walk then reaches it from an anchor further back.
#[cpu_version(Generic)]
#[rustfmt::skip::macros(tk)]
pub(super) fn paren_anchor(tokens: &TokensView, p: usize) -> Option<Anchor> {
    let cpu = BASELINE;

    match tokens.prev_token(p, cpu) {
        Prev::None => Some(Anchor::Expr(p)),
        Prev::Word(kp, tk!(KwIf | KwWhile | KwFor | KwWith | KwSwitch | KwCatch))
            if !tokens.property_name(kp, cpu) =>
        {
            Some(Anchor::Stmt(kp))
        }
        Prev::Word(kp, tk!(KwAwait)) => match tokens.prev_token(kp, cpu) {
            Prev::Word(fp, tk!(KwFor)) if !tokens.property_name(fp, cpu) => Some(Anchor::Stmt(fp)),
            _ => Some(Anchor::Expr(p)),
        },
        Prev::Word(
            _,
            0 | tk!(
                KwThis | KwSuper | KwReturn | KwThrow | KwTypeof | KwYield | KwVoid | KwDelete | KwIn
                | KwOf | KwInstanceof | KwCase | KwElse | KwDo | KwAsync | KwNull | KwTrue | KwFalse
            )
        ) => Some(Anchor::Expr(p)),
        Prev::Word(..) => None,
        Prev::Op(q, c) => match c {
            b')' | b']' | b'}' | b'!' | b'+' | b'-' | b'*' | b'/' | b'%' | b'^' | b'~' => {
                Some(Anchor::Expr(p))
            }
            b'>' if !(q > 0 && tokens.src[q - 1] == b'=') => Some(Anchor::Expr(p)),
            _ => None,
        },
        Prev::Other(q) => match tokens.base_kind(q, cpu) {
            tk!(
                String | Number | BigInt | TemplateNoSub | TemplateTail | RegExp | PrivateIdent
            ) => Some(Anchor::Expr(p)),
            _ => None,
        },
    }
}
