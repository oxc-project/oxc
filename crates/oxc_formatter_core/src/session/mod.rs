//! Per-run execution unit shared by a root formatter and its embedded children.

pub mod embedded;
pub mod placeholder;

use std::{cell::RefCell, rc::Rc, sync::Arc};

use oxc_allocator::Allocator;
use oxc_diagnostics::OxcDiagnostic;

use crate::{
    DispatchRequest, DispatchResponse, Document, EmbeddedIr, FormatDispatcher, LineEnding,
    PrinterOptions, UniqueGroupIdBuilder,
};

/// Upper bound on nested embedded dispatches;
/// exceeding it is an operational error, catching accidental A-in-B-in-A infinite recursion.
/// Real nesting is shallow (css-in-md-in-js would be 3); 8 is a generous ceiling.
const MAX_DISPATCH_DEPTH: u8 = 8;

/// String-in/string-out embedded formatter: `(language, code, print_width)` to formatted code.
///
/// The string-out channel's session-carried contract, for consumers whose result must come back as TEXT
/// (currently a JSDoc fence re-embedded line-by-line into a comment).
/// `print_width` is the caller's effective width at the embedding position
/// (e.g. a JSDoc fence's comment-content width minus the fence indent).
/// The returned text carries no trailing whitespace (implementations trim before returning).
/// `Err` means "keep the input verbatim".
pub type StringEmbedder = Arc<dyn Fn(&str, &str, usize) -> Result<String, String> + Send + Sync>;

/// Print-time batch sorter for the classes referenced by `FormatElement::TailwindClass(index)`;
/// runs once when a root formatter finalizes its `Document` ([`FormatSession::take_sorted_tailwind_classes`]).
///
/// `Err` fails the root's format: printing the classes unsorted would hide e.g. a wrong stylesheet path.
/// A JSDoc code block sorts on its own, so there it only keeps the block verbatim.
pub type TailwindSorter = Arc<dyn Fn(Vec<String>) -> Result<Vec<String>, String> + Send + Sync>;

/// The three per-run services a host installs on a [`FormatSession`], one field per duty, and the off flag core applies to dispatch.
///
/// Core only transports them; consumers invoke via [`FormatSession::dispatch`] /
/// [`FormatSession::string_embedder`] / [`FormatSession::take_sorted_tailwind_classes`].
/// `None` anywhere means "this run does not provide that service" and each consumer degrades gracefully.
#[derive(Clone, Default)]
pub struct SessionServices {
    /// IR channel: embedded-language dispatch merging child IR into the parent's document.
    pub dispatcher: Option<FormatDispatcher>,
    /// String channel: string-in/string-out embedded formatting (see [`StringEmbedder`]).
    pub string_embedder: Option<StringEmbedder>,
    /// Print-time service: batch Tailwind class sorting (see [`TailwindSorter`]).
    pub tailwind_sorter: Option<TailwindSorter>,
    /// `embeddedLanguageFormatting: off`: an embedded language stays as written,
    /// though the dispatcher is installed (see [`FormatSession::formats_embedded_languages`]).
    pub embedded_languages_off: bool,
}

/// Document-envelope semantics of the input being formatted.
///
/// This describes ONLY who owns file-level envelope concerns (front matter, BOM).
/// It never selects parser dialects or tolerances: css-in-js and a JSDoc CSS fence are both [`InputKind::Fragment`],
/// yet parse in different modes, that difference travels as pair-specific dispatch context, not here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InputKind {
    /// A root selected by filepath and config resolution.
    /// The only input that may own a BOM and (for supporting hosts) front matter.
    PhysicalFile,
    /// A complete document a host formatter passes as embedded input
    /// (e.g. a whole fenced stylesheet in Markdown).
    VirtualDocument,
    /// A grammar fragment such as css-in-js or a JSDoc fence.
    /// Never acquires file semantics, even when its head looks like front matter.
    Fragment,
}

impl InputKind {
    /// Whether this input kind formats a leading front matter block as an envelope:
    /// `true` for roots and complete embedded documents,
    /// `false` for a [`Self::Fragment`] (its head is content, not an envelope).
    pub fn owns_front_matter(self) -> bool {
        matches!(self, Self::PhysicalFile | Self::VirtualDocument)
    }
}

/// Execution unit threaded through a formatting run: one arena, one `GroupId` space,
/// one Tailwind class scope, the run's [`SessionServices`], plus the input's envelope semantics.
///
/// The same type serves standalone roots and dispatched children,
/// so any formatter (not just JS) can dispatch embedded languages.
/// Cloning hands out another handle to the SAME session (shared `GroupId` space and class scope, same depth);
/// the session for one embedded child is derived internally by [`Self::dispatch`].
#[derive(Clone)]
pub struct FormatSession<'a> {
    allocator: &'a Allocator,
    group_id_builder: Arc<UniqueGroupIdBuilder>,
    /// Pre-sort classes referenced by `FormatElement::TailwindClass(index)`, one scope per root `Document`.
    ///
    /// A dispatched child shares its parent's scope, so it adds classes straight into the parent's index space
    /// (no remap, which could never reach a `TailwindClass` below an `Interned` / `BestFitting` boundary).
    /// A root formatter opens a fresh scope ([`Self::with_new_tailwind_scope`]),
    /// so a root nested on the same session (e.g. a JSDoc snippet) never takes its host's classes.
    ///
    /// A child whose doc is discarded (an all-or-nothing embed site, a child failing midway)
    /// leaves its classes as unreferenced entries, which are inert:
    /// the sorter reorders classes WITHIN each string, never the vector,
    /// so indices stay stable and unprinted entries never reach the output.
    ///
    /// The scope also records which of its classes stay out of the sort ([`Self::add_unsorted_class`]).
    tailwind_scope: Rc<RefCell<TailwindScope>>,
    services: SessionServices,
    input_kind: InputKind,
    dispatch_depth: u8,
}

/// The classes of one root `Document`, see [`FormatSession`]'s `tailwind_scope`.
#[derive(Default)]
struct TailwindScope {
    classes: Vec<String>,
    /// Indices into `classes` that are never sent to the sorter, in ascending order.
    unsorted_indices: Vec<usize>,
}

impl<'a> FormatSession<'a> {
    /// Creates a service-less root session
    /// (standalone runs: embeds stay as-is, Tailwind classes print unsorted).
    /// Hosts that install services use [`Self::with_services`].
    /// Children are derived internally by [`Self::dispatch`], never re-rooted,
    /// so the `GroupId` space stays shared.
    pub fn new(allocator: &'a Allocator, input_kind: InputKind) -> Self {
        Self::with_services(allocator, input_kind, SessionServices::default())
    }

    /// Like [`Self::new`], with the host's [`SessionServices`] installed.
    pub fn with_services(
        allocator: &'a Allocator,
        input_kind: InputKind,
        services: SessionServices,
    ) -> Self {
        Self {
            allocator,
            group_id_builder: Arc::new(UniqueGroupIdBuilder::default()),
            tailwind_scope: Rc::default(),
            services,
            input_kind,
            dispatch_depth: 0,
        }
    }

    /// Derives the session for one embedded child: same arena, `GroupId` space,
    /// and services; the child's envelope semantics and one more dispatch level.
    /// Private on purpose: [`Self::dispatch`] is the only caller,
    /// which makes "children never re-root the `GroupId` space or reset the depth" a compiler-checked fact.
    #[must_use]
    fn derive_child(&self, input_kind: InputKind) -> Self {
        Self {
            allocator: self.allocator,
            group_id_builder: Arc::clone(&self.group_id_builder),
            tailwind_scope: Rc::clone(&self.tailwind_scope),
            services: self.services.clone(),
            input_kind,
            dispatch_depth: self.dispatch_depth + 1,
        }
    }

    /// Whether embedded languages are formatted: a dispatcher is installed, and not under `embeddedLanguageFormatting: off`
    /// (an embedded part stays as written, and the host lays it out as one it does not format).
    /// `false` for a plain standalone run too.
    pub fn formats_embedded_languages(&self) -> bool {
        self.services.dispatcher.is_some() && !self.services.embedded_languages_off
    }

    /// Formats one embedded-language request on a child session derived from this one.
    ///
    /// See [`DispatchResponse`] for the `PreserveOriginal`-vs-`Err` contract; this method adds three rules:
    /// - no dispatcher installed (plain standalone run) and `embeddedLanguageFormatting: off` are the deliberate `Ok(DispatchResponse::PreserveOriginal)`,
    ///   `off` but for a part in the host's own language ([`DispatchRequest::host_language`])
    /// - a request text starting with U+FEFF is deliberately preserved:
    ///   in an embedded position it is content, not a BOM (formatting must not swallow it), and no child entry handles it
    /// - reaching `MAX_DISPATCH_DEPTH` is an `Err`
    ///
    /// The callback receives the derived child session.
    ///
    /// # Errors
    /// Operational failures only (recursion limit, transport/internal errors).
    pub fn dispatch(
        &self,
        request: DispatchRequest<'a, '_>,
    ) -> Result<DispatchResponse<'a>, String> {
        let Some(dispatcher) = self
            .services
            .dispatcher
            .as_ref()
            .filter(|_| request.host_language || !self.services.embedded_languages_off)
        else {
            return Ok(DispatchResponse::PreserveOriginal);
        };
        if request.text.starts_with('\u{feff}') {
            return Ok(DispatchResponse::PreserveOriginal);
        }
        if self.dispatch_depth >= MAX_DISPATCH_DEPTH {
            return Err(format!(
                "embedded dispatch exceeded the recursion limit ({MAX_DISPATCH_DEPTH})"
            ));
        }

        let child = self.derive_child(request.input_kind);
        dispatcher(&child, request)
    }

    /// Formats one embedded request and prints the result to text:
    /// dispatch in a fresh Tailwind scope → sort that scope → [`Document`] print.
    ///
    /// The string-out counterpart of [`Self::dispatch`], for consumers whose result
    /// must come back as TEXT. The caller supplies `printer_options`, typically its own
    /// print options with the embedding position's effective width, and owns any
    /// re-embedding conventions (e.g. trailing-newline handling) on the returned text.
    /// The line ending is always `Lf`: the text goes back into the parent's IR, which only takes `\n`.
    /// A text consumer has no parent index space, so the child's Tailwind classes
    /// collect in a fresh scope and sort locally instead of joining this session's scope.
    ///
    /// Returns `Ok(None)` when the dispatch deliberately preserved the input
    /// (see [`DispatchResponse::PreserveOriginal`]); the caller keeps its original text.
    ///
    /// # Errors
    /// Operational failures only (dispatch transport, recursion limit, Tailwind sorting, print).
    pub fn dispatch_to_string(
        &self,
        request: DispatchRequest<'a, '_>,
        printer_options: PrinterOptions,
    ) -> Result<Option<String>, String> {
        let text_len = request.text.len();
        let scoped = self.with_new_tailwind_scope();
        let DispatchResponse::Formatted(EmbeddedIr { ir: doc }) = scoped.dispatch(request)? else {
            return Ok(None);
        };

        let classes = scoped.take_sorted_tailwind_classes().map_err(|err| err.to_string())?;
        let code = Document::new(doc, classes)
            .print(text_len, printer_options.with_line_ending(LineEnding::Lf))
            .map_err(|err| err.to_string())?
            .into_code();
        Ok(Some(code))
    }

    /// The arena shared between the root and every embedded child.
    #[inline]
    pub fn allocator(&self) -> &'a Allocator {
        self.allocator
    }

    /// The `GroupId` space shared between the root and every embedded child.
    #[inline]
    pub fn group_id_builder(&self) -> &UniqueGroupIdBuilder {
        &self.group_id_builder
    }

    /// Envelope semantics of the input this session formats.
    pub fn input_kind(&self) -> InputKind {
        self.input_kind
    }

    /// How many dispatches deep this session is (`0` for a root):
    /// nested embeds tell their own markers apart by it.
    pub fn dispatch_depth(&self) -> u8 {
        self.dispatch_depth
    }

    /// The string channel service ([`StringEmbedder`]), when this run installs one.
    /// (A handle rather than an invoking method; see the alias for the `Err`-means-verbatim contract.)
    pub fn string_embedder(&self) -> Option<&StringEmbedder> {
        self.services.string_embedder.as_ref()
    }

    /// Another handle to this session with an empty Tailwind class scope, for a root `Document`.
    /// Children dispatched from the returned session share the new scope.
    #[must_use]
    pub fn with_new_tailwind_scope(&self) -> Self {
        Self { tailwind_scope: Rc::default(), ..self.clone() }
    }

    /// Registers a pre-sort class string in the current scope,
    /// returning its index for `FormatElement::TailwindClass`.
    pub fn add_tailwind_class(&self, class: String) -> usize {
        let mut scope = self.tailwind_scope.borrow_mut();
        scope.classes.push(class);
        scope.classes.len() - 1
    }

    /// Registers a class string in the current scope that is never sent to the sorter,
    /// returning its index for `FormatElement::TailwindClass`:
    /// for a class list a formatter only needs to print by index (one that wraps but is not sorted).
    pub fn add_unsorted_class(&self, class: String) -> usize {
        let mut scope = self.tailwind_scope.borrow_mut();
        scope.classes.push(class);
        let index = scope.classes.len() - 1;
        scope.unsorted_indices.push(index);
        index
    }

    /// Whether a class string is registered in the current scope:
    /// with none, no IR refers to one, and a host has none to escape.
    pub fn has_tailwind_classes(&self) -> bool {
        !self.tailwind_scope.borrow().classes.is_empty()
    }

    /// Rewrites a class string registered in the current scope, before the sort:
    /// a host re-escaping the texts of a child's IR (`map_text_in_ir`) escapes the classes it refers to by index
    /// ([`crate::for_each_class_index_in_ir`]) with this, once each.
    /// The sorter only reorders whitespace-separated classes, so escaping before it is the same as after.
    pub fn map_tailwind_class(&self, index: usize, map: impl FnOnce(&str) -> Option<String>) {
        let mut scope = self.tailwind_scope.borrow_mut();
        if let Some(class) = scope.classes.get_mut(index)
            && let Some(mapped) = map(class)
        {
            *class = mapped;
        }
    }

    /// A copy of the current scope's classes, unsorted,
    /// for printing a sub-document before the root finalizes (the scope stays intact).
    pub fn unsorted_tailwind_classes(&self) -> Vec<String> {
        self.tailwind_scope.borrow().classes.clone()
    }

    /// Takes the current scope's classes, sorted through the print-time service ([`TailwindSorter`])
    /// or unsorted when this run installs no sorter.
    /// Classes added with [`Self::add_unsorted_class`] keep their content and never reach the sorter.
    /// Called once by a root formatter when it finalizes its `Document`.
    ///
    /// # Errors
    /// The sorter failed.
    pub fn take_sorted_tailwind_classes(&self) -> Result<Vec<String>, OxcDiagnostic> {
        let TailwindScope { mut classes, unsorted_indices } = self.tailwind_scope.take();
        let Some(sort) = &self.services.tailwind_sorter else {
            return Ok(classes);
        };
        let sort = |classes: Vec<String>| {
            let len = classes.len();
            let sorted = sort(classes).map_err(|err| {
                OxcDiagnostic::error(format!("Failed to sort Tailwind CSS classes\n{err}"))
            })?;
            // `TailwindClass { index, .. }` stays valid only if the sorter keeps one entry per class, in order
            debug_assert_eq!(sorted.len(), len, "TailwindSorter must keep one entry per class");
            Ok::<_, OxcDiagnostic>(sorted)
        };
        if unsorted_indices.is_empty() {
            return if classes.is_empty() { Ok(classes) } else { sort(classes) };
        }

        let mut is_unsorted = vec![false; classes.len()];
        for index in unsorted_indices {
            is_unsorted[index] = true;
        }
        let sortable: Vec<String> = classes
            .iter()
            .zip(&is_unsorted)
            .filter(|(_, unsorted)| !**unsorted)
            .map(|(class, _)| class.clone())
            .collect();
        if sortable.is_empty() {
            return Ok(classes);
        }
        // The sorted strings go back into the slots they were taken from;
        // a sorter returning fewer leaves the remaining slots with their collected content.
        let mut sorted = sort(sortable)?.into_iter();
        for (class, unsorted) in classes.iter_mut().zip(&is_unsorted) {
            if !unsorted && let Some(sorted_class) = sorted.next() {
                *class = sorted_class;
            }
        }
        Ok(classes)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use oxc_allocator::{Allocator, ArenaVec};

    use super::{FormatSession, InputKind, MAX_DISPATCH_DEPTH, SessionServices, TailwindSorter};
    use crate::{
        DispatchRequest, DispatchResponse, Document, EmbeddedIr, FormatDispatcher, FormatElement,
        FormatState, Interned, PrinterOptions,
    };

    fn request<'a, 'r>() -> DispatchRequest<'a, 'r> {
        DispatchRequest {
            language: "yaml",
            text: "",
            input_kind: InputKind::Fragment,
            parent_context: None,
            preformatted: None,
            host_language: false,
        }
    }

    #[test]
    fn dispatch_without_dispatcher_preserves_original() {
        let allocator = Allocator::default();
        let session = FormatSession::new(&allocator, InputKind::PhysicalFile);

        assert!(matches!(session.dispatch(request()), Ok(DispatchResponse::PreserveOriginal)));
    }

    #[test]
    fn dispatch_under_embedded_languages_off_preserves_original() {
        let allocator = Allocator::default();
        let dispatcher: FormatDispatcher = Arc::new(|ctx, _request| {
            Ok(DispatchResponse::Formatted(EmbeddedIr { ir: ArenaVec::new_in(&ctx.allocator()) }))
        });
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices {
                dispatcher: Some(dispatcher),
                embedded_languages_off: true,
                ..SessionServices::default()
            },
        );

        assert!(!session.formats_embedded_languages());
        assert!(matches!(session.dispatch(request()), Ok(DispatchResponse::PreserveOriginal)));
        // But a part in the host's own language
        let host_language = DispatchRequest { host_language: true, ..request() };
        assert!(matches!(session.dispatch(host_language), Ok(DispatchResponse::Formatted(_))));
    }

    #[test]
    fn dispatch_preserves_a_bom_headed_text() {
        let allocator = Allocator::default();
        let dispatcher: FormatDispatcher = Arc::new(|ctx, _request| {
            Ok(DispatchResponse::Formatted(EmbeddedIr { ir: ArenaVec::new_in(&ctx.allocator()) }))
        });
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices { dispatcher: Some(dispatcher), ..SessionServices::default() },
        );

        let bom_request = DispatchRequest { text: "\u{feff}a: 1", ..request() };
        assert!(matches!(session.dispatch(bom_request), Ok(DispatchResponse::PreserveOriginal)));
        // A non-leading U+FEFF is ordinary content and formats normally
        let inner_request = DispatchRequest { text: "a: \u{feff}1", ..request() };
        assert!(matches!(session.dispatch(inner_request), Ok(DispatchResponse::Formatted(_))));
    }

    #[test]
    fn dispatch_stops_at_the_depth_limit() {
        let allocator = Allocator::default();
        let dispatcher: FormatDispatcher = Arc::new(|ctx, _request| {
            Ok(DispatchResponse::Formatted(EmbeddedIr { ir: ArenaVec::new_in(&ctx.allocator()) }))
        });
        let mut session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices { dispatcher: Some(dispatcher), ..SessionServices::default() },
        );

        assert!(matches!(session.dispatch(request()), Ok(DispatchResponse::Formatted(_))));
        for _ in 0..MAX_DISPATCH_DEPTH {
            session = session.derive_child(InputKind::Fragment);
        }
        assert!(session.dispatch(request()).is_err());
    }

    #[test]
    fn dispatch_propagates_operational_errors() {
        let allocator = Allocator::default();
        let dispatcher: FormatDispatcher = Arc::new(|_ctx, _request| Err("boom".to_string()));
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices { dispatcher: Some(dispatcher), ..SessionServices::default() },
        );

        assert_eq!(session.dispatch(request()).err().as_deref(), Some("boom"));
    }

    #[test]
    fn derived_child_shares_the_group_id_space() {
        let allocator = Allocator::default();
        let parent = FormatSession::new(&allocator, InputKind::PhysicalFile);
        let child = parent.derive_child(InputKind::Fragment);

        assert_eq!(child.input_kind(), InputKind::Fragment);
        assert_eq!(child.dispatch_depth, 1);
        // Ids stay unique across the boundary; independent builders would
        // both hand out the same first id.
        assert_ne!(parent.group_id_builder().group_id("a"), child.group_id_builder().group_id("b"));
    }

    #[test]
    fn states_built_from_one_session_share_the_group_id_space() {
        let allocator = Allocator::default();
        let session = FormatSession::new(&allocator, InputKind::PhysicalFile);

        let parent_state = FormatState::new_with_session((), session.clone());
        let child_state = FormatState::new_with_session((), session);

        // Ids stay unique across the two states;
        // independent builders would both hand out the same first id.
        assert_ne!(parent_state.group_id("parent"), child_state.group_id("child"));
    }

    /// Reverses the words of each class string, so a sorted class is distinguishable from an unsorted one.
    fn reversing_sorter() -> TailwindSorter {
        Arc::new(|classes: Vec<String>| {
            Ok(classes.iter().map(|c| c.split(' ').rev().collect::<Vec<_>>().join(" ")).collect())
        })
    }

    #[test]
    fn child_class_below_interned_resolves_in_the_parent_scope() {
        let allocator = Allocator::default();
        // The child wraps its class in `Interned`, which a parent-side index remap could never reach
        let dispatcher: FormatDispatcher = Arc::new(|ctx, _request| {
            let index = ctx.add_tailwind_class("c d".to_string());
            let inner =
                ArenaVec::from_array_in([FormatElement::tailwind_class(index)], &ctx.allocator());
            let doc = ArenaVec::from_array_in(
                [FormatElement::Interned(Interned::new(inner))],
                &ctx.allocator(),
            );
            Ok(DispatchResponse::Formatted(EmbeddedIr { ir: doc }))
        });
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices {
                dispatcher: Some(dispatcher),
                tailwind_sorter: Some(reversing_sorter()),
                ..SessionServices::default()
            },
        );

        // The parent's own class comes first, so the child's local index 0 would collide with it
        let parent_index = session.add_tailwind_class("a b".to_string());
        let Ok(DispatchResponse::Formatted(payload)) = session.dispatch(request()) else {
            panic!("expected a formatted child");
        };
        let mut elements = ArenaVec::from_array_in(
            [FormatElement::tailwind_class(parent_index), FormatElement::Space],
            &&allocator,
        );
        elements.extend(payload.ir);

        let printed = Document::new(elements, session.take_sorted_tailwind_classes().unwrap())
            .print(0, PrinterOptions::default())
            .unwrap();
        assert_eq!(printed.as_code(), "b a d c");
    }

    #[test]
    fn nested_root_scope_keeps_the_host_classes() {
        let allocator = Allocator::default();
        let host = FormatSession::new(&allocator, InputKind::PhysicalFile);
        host.add_tailwind_class("host".to_string());

        // A root finalized on the same session (e.g. a JSDoc snippet) takes only its own scope
        let nested = host.with_new_tailwind_scope();
        nested.add_tailwind_class("nested".to_string());
        assert_eq!(nested.take_sorted_tailwind_classes().unwrap(), ["nested"]);
        assert_eq!(host.take_sorted_tailwind_classes().unwrap(), ["host"]);
    }

    #[test]
    fn unsorted_classes_skip_the_sorter_and_keep_their_slots() {
        let allocator = Allocator::default();
        let session = FormatSession::with_services(
            &allocator,
            InputKind::PhysicalFile,
            SessionServices {
                tailwind_sorter: Some(reversing_sorter()),
                ..SessionServices::default()
            },
        );

        assert_eq!(session.add_tailwind_class("a b".to_string()), 0);
        assert_eq!(session.add_unsorted_class("c d".to_string()), 1);
        assert_eq!(session.add_tailwind_class("e f".to_string()), 2);
        assert_eq!(session.take_sorted_tailwind_classes().unwrap(), ["b a", "c d", "f e"]);
    }

    #[test]
    fn compatibility_wrapper_keeps_independent_spaces() {
        let allocator = Allocator::default();
        let a = FormatState::new((), &allocator);
        let b = FormatState::new((), &allocator);

        // Pre-session behavior, pinned: two plain states are unrelated runs.
        assert_eq!(a.group_id("a"), b.group_id("b"));
    }
}
