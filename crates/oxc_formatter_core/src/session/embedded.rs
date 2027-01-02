//! Embedded-language formatting infrastructure.
//!
//! All formatters are peers:
//! any formatter may act as a parent (containing embedded code) or as a child (being embedded).
//!
//! Only the entry formatter is called directly by the orchestrator (oxfmt);
//! every further embedded call goes through a [`FormatDispatcher`] that the orchestrator assembles,
//! mapping a language name to a formatter implementation (or a fallback).
//!
//! Core only carries the shared plumbing (arena, group-id space, Tailwind class scope, recursion handle, IR a parent formatted first);
//! anything truly language-pair specific crosses as a `dyn Any` passthrough.
//! Core knows nothing about any concrete language.

use std::{any::Any, sync::Arc};

use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::{Allocator, ArenaVec};
use oxc_diagnostics::OxcDiagnostic;

use crate::{
    FormatContext, FormatElement, FormatSession, Formatter, InputKind,
    format_element::{BestFittingElement, Interned},
    write::formatter::intern_exact,
};

/// One embedded-language formatting request, as the host formatter states it.
///
/// `'a` is the lifetime of the session's arena, `'r` is the lifetime of the request.
pub struct DispatchRequest<'a, 'r> {
    /// Generic language identifier (e.g. `"css"`, `"graphql"`), or a code fence's name as written;
    /// the dispatcher implementation maps it to its own parser/language names.
    pub language: &'r str,
    /// The code to format.
    ///
    /// It lives as long as the session's arena, so the child can parse it in place,
    /// and the IR it returns can refer to it.
    pub text: &'a str,
    /// Envelope semantics of the child input, as declared by the host.
    pub input_kind: InputKind,
    /// Parent→child language-pair specific data,
    /// downcast by the implementation (`None` for most pairs; e.g. JS's `CssInJsTemplate`).
    /// Only parent→child: a child formats what the parent asks for, it reports nothing back.
    pub parent_context: Option<&'r dyn Any>,
    /// The parent's own syntax in `text`, masked so the child parses it, and the IR the parent formatted first for it;
    /// `None` for a pair that does not need it.
    pub preformatted: Option<Preformatted<'a>>,
    /// The part is in the host's own language, not one embedded in it (Astro's frontmatter and `{}`, whose code is JS):
    /// it formats under `embeddedLanguageFormatting: off`.
    pub host_language: bool,
}

/// What a parent writes in a child's [`DispatchRequest::text`] so the child parses it, not to print
/// (Astro's markup in its JS, `{a && <b>…</b>}`), and where `text` is in the parent's source.
///
/// The sibling of [`FormatElement::EmbedPlaceholder`], which the parent substitutes after instead:
/// the child writes [`Self::parts`] while it builds its own IR, so its layout decisions see the real content.
/// All of it lives in the session's arena, as `text` does, so the child keeps it as it is.
#[derive(Clone, Copy)]
pub struct Preformatted<'a> {
    /// The parent's source, which [`Self::runs`] point into.
    pub source: &'a str,
    /// Where `text` is in [`Self::source`], in ascending order: a run copied from it, or a point (`len` 0) where a node starts or ends
    /// in both (the parent's syntax rewritten in between). A part the child prints as written prints from the source between where its ends map,
    /// and fails where one does not ([`SourceRun::map_range`]).
    pub runs: &'a [SourceRun],
    /// The texts `text` masks, each as it prints at its offset in `text` (of its length there), in ascending order:
    /// the child prints them so where it prints the text itself (a JSX text's words).
    pub masked: &'a [(u32, &'a str)],
    /// IR the parent formatted first, each for the child's node that starts at its offset in `text`, in ascending order.
    /// Each is host IR in the child's, so the parent writes it as a `host_part`, and the child's IR in a `host_frame`
    /// (`builders::host_part`).
    pub parts: &'a [(u32, &'a [FormatElement<'a>])],
}

/// `len` bytes at `at` in a child's text are at `src` in the parent's source ([`Preformatted::runs`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceRun {
    pub at: u32,
    pub src: u32,
    pub len: u32,
}

impl SourceRun {
    /// The source range of `start..end` in a child's text, if both ends map through `runs` (ascending):
    /// a start by the last entry there (a node starting where another ends), an end by the first;
    /// a run maps its inside and its start (an end: its end), a point its own offset.
    pub fn map_range(runs: &[Self], start: u32, end: u32) -> Option<std::ops::Range<u32>> {
        let map = |run: &Self, offset: u32, is_end: bool| {
            let inside = if is_end {
                run.at < offset && offset <= run.at + run.len
            } else {
                run.at <= offset && offset < run.at + run.len
            };
            (inside || (run.len == 0 && offset == run.at)).then(|| run.src + (offset - run.at))
        };
        let first = runs[..runs.partition_point(|run| run.at <= start)].last()?;
        let last = runs.get(runs.partition_point(|run| run.at + run.len < end))?;
        let range = map(first, start, false)?..map(last, end, true)?;
        (range.start <= range.end).then_some(range)
    }

    /// The source offset nearest to `offset` in a child's text, for an error there:
    /// past a run's end (text the parent wrote, a hole), the run's end.
    pub fn nearest_source(runs: &[Self], offset: u32) -> u32 {
        match runs[..runs.partition_point(|run| run.at <= offset)].last() {
            Some(run) => run.src + (offset - run.at).min(run.len),
            None => runs.first().map_or(0, |run| run.src),
        }
    }
}

impl DispatchRequest<'_, '_> {
    /// [`Self::parent_context`] as a `T`, when the parent passed one.
    pub fn parent_context_as<T: Any>(&self) -> Option<&T> {
        self.parent_context.and_then(|c| c.downcast_ref::<T>())
    }
}

/// The dispatcher's answer to a [`DispatchRequest`].
///
/// [`Self::PreserveOriginal`] is the DELIBERATE "do not format" answer
/// (unsupported language, child parse failure, an envelope the child refuses,
/// embedded formatting turned off): the caller keeps the original source as-is.
/// `Result::Err` around this enum is reserved for operational failures (transport / internal errors);
/// optional-embed callers degrade the same way for both,
/// but the two must never be conflated at the source.
pub enum DispatchResponse<'a> {
    /// The child formatted the request; the parent writes its IR as-is.
    Formatted(EmbeddedIr<'a>),
    /// Deliberately not formatted; keep the original source untouched.
    PreserveOriginal,
    /// The child could not parse the part, and tells a syntax error apart (JS; another child's parse failure is [`Self::PreserveOriginal`]):
    /// the error, its labels pointing into the request's text.
    /// The host decides what it does with it (FORMATTER_POLICY.md "Error semantics"): it keeps the part as written,
    /// or fails the format where the part's boundary is its own grammar's (Astro's `{}`).
    SyntaxError(OxcDiagnostic),
}

/// Dispatcher resolving a language name to a formatter implementation.
///
/// Assembled by the orchestrator (oxfmt), which knows all languages;
/// formatter crates only invoke it via [`FormatSession::dispatch`],
/// which owns the recursion limit, the no-dispatcher case and `embeddedLanguageFormatting: off`.
/// The callback receives the CHILD session, already derived from the caller's
/// (same arena / `GroupId` space / dispatcher, the request's `InputKind`, depth + 1).
pub type FormatDispatcher = Arc<
    dyn for<'a, 'r> Fn(
            &FormatSession<'a>,
            DispatchRequest<'a, 'r>,
        ) -> Result<DispatchResponse<'a>, String>
        + Send
        + Sync,
>;

/// IR built by a language crate's embedded entry point (`format_to_ir`) for one input text,
/// carried by [`DispatchResponse::Formatted`].
///
/// Every language crate's `format_to_ir` returns this shape,
/// so a new child language only has to fill in the fields (no per-crate tuple conventions).
pub struct EmbeddedIr<'a> {
    /// The formatter IR, arena-allocated alongside its elements.
    /// Its `FormatElement::TailwindClass` indices already point into the parent's class scope
    /// (the child session shares it), so the parent writes it as-is.
    pub ir: ArenaVec<'a, FormatElement<'a>>,
}

/// Why a language crate's `format_to_ir` does not format a part.
///
/// For one that tells a syntax error apart (JS's): the dispatcher answers [`DispatchResponse::SyntaxError`] or [`DispatchResponse::PreserveOriginal`] with it.
#[derive(Debug)]
pub enum EmbeddedError {
    /// The code does not parse: its first parse error, its labels in the part's text.
    Syntax(OxcDiagnostic),
    /// The code parses, but does not print as asked or without changing what the host reads of it:
    /// the host keeps it as written.
    Unformattable(OxcDiagnostic),
}

/// Any error but the parse's (a crate that tells none apart returns only these): `?` files it as [`EmbeddedError::Unformattable`].
impl From<OxcDiagnostic> for EmbeddedError {
    fn from(err: OxcDiagnostic) -> Self {
        Self::Unformattable(err)
    }
}

/// Dispatches one embedded fragment and hands out its doc:
/// [`dispatch_ir`] with `InputKind::Fragment`.
pub fn dispatch_fragment_ir<'a, C: FormatContext>(
    f: &Formatter<'_, 'a, C>,
    language: &str,
    text: &'a str,
    parent_context: Option<&dyn Any>,
) -> Option<ArenaVec<'a, FormatElement<'a>>> {
    dispatch_ir(
        f,
        DispatchRequest {
            language,
            text,
            input_kind: InputKind::Fragment,
            parent_context,
            preformatted: None,
            host_language: false,
        },
    )
}

/// Dispatches one embedded request and hands out its doc.
///
/// `None` covers [`DispatchResponse::PreserveOriginal`] and operational errors alike;
/// the caller keeps its original source.
pub fn dispatch_ir<'a, C: FormatContext>(
    f: &Formatter<'_, 'a, C>,
    request: DispatchRequest<'a, '_>,
) -> Option<ArenaVec<'a, FormatElement<'a>>> {
    let Ok(DispatchResponse::Formatted(result)) = f.session().dispatch(request) else {
        return None;
    };
    Some(result.ir)
}

/// Rebuild an embedded IR, descending into BestFitting variants and interned content.
///
/// `map_text` receives each `Text` and `Token` run (a child may print any character as a token, e.g. JS's `` ` ``)
/// and what prints right after it ([NextText]), for a rewrite of a sequence the IR may split across elements;
/// it either pushes replacement elements into the output and returns `true`, or returns `false` to keep the element unchanged.
/// The `Text`s it pushes itself (not inside a pushed subtree) in place of a `text(..).without_expand_parent()` keep that flag.
/// A shared `Interned` subtree is rebuilt once and the rebuilt element re-shared.
/// Nothing is rebuilt until the first change, an IR with none is returned as is.
/// The texts of an inner host's parts (`host_part`) in the IR are mapped too: they are the child's content to this host.
pub fn map_text_in_ir<'a, F>(
    ir: ArenaVec<'a, FormatElement<'a>>,
    allocator: &'a Allocator,
    map_text: &mut F,
) -> ArenaVec<'a, FormatElement<'a>>
where
    F: FnMut(&'a str, NextText<'_, 'a>, &mut ArenaVec<'a, FormatElement<'a>>) -> bool,
{
    let mut interned_cache = FxHashMap::default();
    map_text_in_ir_impl(&ir, allocator, map_text, &mut interned_cache).unwrap_or(ir)
}

/// What prints right after a `Text` or `Token` run of an embedded IR (see [map_text_in_ir]).
#[derive(Clone, Copy)]
pub struct NextText<'s, 'a> {
    rest: &'s [FormatElement<'a>],
}

impl NextText<'_, '_> {
    /// Nothing prints right after the text: for a text outside an IR (a class string the session holds).
    pub fn end() -> Self {
        Self { rest: &[] }
    }
}

impl<'a> NextText<'_, 'a> {
    /// The first non-empty `Text` or `Token` after the run in its slice with only tags in between,
    /// which print nothing: `None` for anything else in between (a line, a space, interned content) or the slice's end.
    ///
    /// The content of a tag that may not print (conditional content, a line suffix) is read as printed:
    /// a rewrite has to read the same when it does not, and a text after it is a known miss (no IR is known to put one there).
    pub fn first(self) -> Option<&'a str> {
        for element in self.rest {
            match element {
                FormatElement::Text { text, .. } | FormatElement::Token { text } => {
                    if !text.as_str().is_empty() {
                        return Some(text.as_str());
                    }
                }
                FormatElement::Tag(_) => {}
                _ => return None,
            }
        }
        None
    }
}

/// Whether a `Text` or `Token` run of an embedded IR satisfies `predicate`,
/// descending into BestFitting variants and interned content (a shared `Interned` subtree once).
pub fn any_text_in_ir(ir: &[FormatElement<'_>], predicate: &mut impl FnMut(&str) -> bool) -> bool {
    fn walk<'a>(
        ir: &[FormatElement<'a>],
        predicate: &mut impl FnMut(&str) -> bool,
        visited: &mut FxHashSet<Interned<'a>>,
    ) -> bool {
        ir.iter().any(|element| match element {
            FormatElement::Text { text, .. } | FormatElement::Token { text } => {
                predicate(text.as_str())
            }
            FormatElement::BestFitting(best_fitting) => {
                best_fitting.variants().iter().any(|variant| walk(variant, predicate, visited))
            }
            FormatElement::Interned(interned) => {
                visited.insert(interned.clone()) && walk(interned, predicate, visited)
            }
            _ => false,
        })
    }
    walk(ir, predicate, &mut FxHashSet::default())
}

/// Calls `visit` with the index of every class string registered with the session that the IR refers to.
///
/// Registered by `FormatSession::add_tailwind_class` or `add_unsorted_class`; descending into BestFitting variants and interned content (a shared `Interned` subtree once).
/// An index can be visited more than once (both forms of a `BestFitting` refer to the same string).
pub fn for_each_class_index_in_ir(ir: &[FormatElement<'_>], visit: &mut impl FnMut(usize)) {
    fn walk<'a>(
        ir: &[FormatElement<'a>],
        visit: &mut impl FnMut(usize),
        visited: &mut FxHashSet<Interned<'a>>,
    ) {
        for element in ir {
            match element {
                FormatElement::TailwindClass { index, .. } => visit(*index),
                FormatElement::BestFitting(best_fitting) => {
                    for variant in best_fitting.variants() {
                        walk(variant, visit, visited);
                    }
                }
                FormatElement::Interned(interned) if visited.insert(interned.clone()) => {
                    walk(interned, visit, visited);
                }
                _ => {}
            }
        }
    }
    walk(ir, visit, &mut FxHashSet::default());
}

/// Returns `None` if no element changed.
#[expect(clippy::option_option)]
fn map_text_in_ir_impl<'a, F>(
    ir: &[FormatElement<'a>],
    allocator: &'a Allocator,
    map_text: &mut F,
    // `None` for an unchanged subtree, `Some(None)` for one rebuilt empty
    interned_cache: &mut FxHashMap<Interned<'a>, Option<Option<FormatElement<'a>>>>,
) -> Option<ArenaVec<'a, FormatElement<'a>>>
where
    F: FnMut(&'a str, NextText<'_, 'a>, &mut ArenaVec<'a, FormatElement<'a>>) -> bool,
{
    // Holds nothing until the first change, then the rebuilt IR
    let mut out = ArenaVec::new_in(&allocator);
    let mut rebuilt = false;
    for (index, element) in ir.iter().enumerate() {
        let next = NextText { rest: &ir[index + 1..] };
        let changed = match element {
            FormatElement::Text { text, width } => {
                let start = out.len();
                let changed = map_text(text.as_str(), next, &mut out);
                // The texts replacing a `without_expand_parent()` one keep it
                if width.is_multiline() && !width.propagates_expand() {
                    for element in &mut out[start..] {
                        if let FormatElement::Text { width: replaced, .. } = element {
                            *replaced = replaced.without_expand_parent();
                        }
                    }
                }
                changed
            }
            FormatElement::Token { text } => map_text(text.as_str(), next, &mut out),
            FormatElement::BestFitting(best_fitting) => {
                let mut changed = false;
                let mut variants =
                    ArenaVec::with_capacity_in(best_fitting.variants().len(), &allocator);
                for variant in best_fitting.variants() {
                    match map_text_in_ir_impl(variant, allocator, map_text, interned_cache) {
                        Some(mapped) => {
                            changed = true;
                            variants.push(mapped.into_arena_slice());
                        }
                        None => variants.push(variant),
                    }
                }
                changed && {
                    // SAFETY: This rebuild preserves the original BestFitting's variant count.
                    out.push(FormatElement::BestFitting(unsafe {
                        BestFittingElement::from_vec_unchecked(variants)
                    }));
                    true
                }
            }
            FormatElement::Interned(interned) => {
                let mapped = if let Some(mapped) = interned_cache.get(interned) {
                    mapped.clone()
                } else {
                    let mapped = map_text_in_ir_impl(interned, allocator, map_text, interned_cache)
                        .map(|mapped| intern_exact(allocator, mapped.into_iter()));
                    interned_cache.insert(interned.clone(), mapped.clone());
                    mapped
                };
                mapped.is_some_and(|mapped| {
                    out.extend(mapped);
                    true
                })
            }
            _ => false,
        };
        if rebuilt {
            if !changed {
                out.push(element.clone());
            }
        } else if changed {
            // Put the elements before the first change in front of its replacement
            out.reserve(ir.len() - 1);
            out.splice(0..0, ir[..index].iter().cloned());
            rebuilt = true;
        }
    }
    rebuilt.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::{FormatElement, NextText, SourceRun};
    use crate::{IndentWidth, format_element::LineMode, tag::Tag};

    #[test]
    fn next_text() {
        let text = |s| FormatElement::text(s, IndentWidth::default());
        let first = |rest: &[FormatElement<'_>]| NextText { rest }.first().map(str::to_string);

        // Through tags and an empty text: `$` then `{{` across an attribute's group
        assert_eq!(first(&[text("{{")]).as_deref(), Some("{{"));
        assert_eq!(
            first(&[FormatElement::Tag(Tag::StartIndent), text(""), FormatElement::token("{{")])
                .as_deref(),
            Some("{{")
        );
        assert_eq!(first(&[text("x"), text("{")]).as_deref(), Some("x"));
        // Nothing that may print in between, nor the slice's end
        assert_eq!(first(&[FormatElement::Space, text("{")]), None);
        assert_eq!(first(&[FormatElement::Line(LineMode::Soft), text("{")]), None);
        assert_eq!(first(&[FormatElement::Tag(Tag::StartIndent)]), None);
    }

    #[test]
    fn source_run_map_range() {
        // `ab` copied from 10, a node rewritten as 3 bytes from 20 to 25 (points), `cd` copied from 30
        let runs = [
            SourceRun { at: 0, src: 10, len: 2 },
            SourceRun { at: 2, src: 20, len: 0 },
            SourceRun { at: 5, src: 25, len: 0 },
            SourceRun { at: 5, src: 30, len: 2 },
        ];
        let map = |start, end| SourceRun::map_range(&runs, start, end);
        // A run's inside and end
        assert_eq!(map(0, 1), Some(10..11));
        assert_eq!(map(1, 2), Some(11..12));
        // A node between its points, a start or an end tying with the run next to it
        assert_eq!(map(2, 5), Some(20..25));
        assert_eq!(map(0, 5), Some(10..25));
        assert_eq!(map(5, 7), Some(30..32));
        assert_eq!(map(2, 7), Some(20..32));
        // An end inside the rewritten node maps nowhere
        assert_eq!(map(0, 3), None);
        assert_eq!(map(3, 7), None);
    }
}
