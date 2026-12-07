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
    /// IR the parent formatted first, for the child to write at the parent's markers in `text` while it builds its own,
    /// so the child's layout decisions see the real content: the `i`th at the `i`th marker, of a form the pair defines.
    /// The sibling of [`FormatElement::EmbedPlaceholder`], which the parent substitutes after instead;
    /// empty for a pair that does not need it.
    /// Each is host IR in the child's, so the parent writes it as a `host_part`, and the child's IR in a `host_frame`
    /// (`builders::host_part`).
    pub preformatted: &'r [&'a [FormatElement<'a>]],
    /// The part is in the host's own language, not one embedded in it (Astro's frontmatter and `{}`, whose code is JS):
    /// it formats under `embeddedLanguageFormatting: off`.
    pub host_language: bool,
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
    /// The host decides what it is: a [`DispatchRequest::host_language`] part's fails the host's format, any other part stays as written.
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
            preformatted: &[],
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
/// `map_text` receives each `Text` and `Token` run (a child may print any character as a token, e.g. JS's `` ` ``);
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
    F: FnMut(&'a str, &mut ArenaVec<'a, FormatElement<'a>>) -> bool,
{
    let mut interned_cache = FxHashMap::default();
    map_text_in_ir_impl(&ir, allocator, map_text, &mut interned_cache).unwrap_or(ir)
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
    F: FnMut(&'a str, &mut ArenaVec<'a, FormatElement<'a>>) -> bool,
{
    // Holds nothing until the first change, then the rebuilt IR
    let mut out = ArenaVec::new_in(&allocator);
    let mut rebuilt = false;
    for (index, element) in ir.iter().enumerate() {
        let changed = match element {
            FormatElement::Text { text, width } => {
                let start = out.len();
                let changed = map_text(text.as_str(), &mut out);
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
            FormatElement::Token { text } => map_text(text.as_str(), &mut out),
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
